//! `aether init` — scaffold a new plugin project.
use anyhow::{Result, bail};
use include_dir::{include_dir, Dir};
use std::path::PathBuf;
use tracing::info;

// Embed all templates at compile time
static TEMPLATES: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/src/templates");

pub async fn run(name: Option<String>, template: String) -> Result<()> {
    let plugin_name = match name {
        Some(n) => n,
        None => {
            // Interactive prompt
            print!("Plugin name: ");
            use std::io::{self, BufRead};
            let stdin = io::stdin();
            stdin.lock().lines().next()
                .transpose()?
                .unwrap_or_else(|| "my-plugin".to_string())
                .trim()
                .to_string()
        }
    };

    let valid_templates = ["vanilla-js", "typescript", "solid-tsx"];
    if !valid_templates.contains(&template.as_str()) {
        bail!("Invalid template '{}'. Choose from: {}", template, valid_templates.join(", "));
    }

    let target_dir = PathBuf::from(&plugin_name);
    if target_dir.exists() {
        bail!("Directory '{}' already exists", plugin_name);
    }

    // Extract template files
    let template_dir = TEMPLATES
        .get_dir(&template)
        .ok_or_else(|| anyhow::anyhow!("Template '{}' not found in binary", template))?;

    extract_template(template_dir, &target_dir, &plugin_name)?;

    println!("\nPlugin '{}' created successfully!", plugin_name);
    println!("\nNext steps:");
    println!("  cd {}", plugin_name);
    println!("  aether dev    # start development with hot-reload");
    println!("  aether build  # build for production");

    Ok(())
}

fn extract_template(dir: &include_dir::Dir, target: &PathBuf, plugin_name: &str) -> Result<()> {
    std::fs::create_dir_all(target)?;

    for file in dir.files() {
        let content = file.contents_utf8()
            .unwrap_or("")
            .replace("{{plugin_name}}", plugin_name)
            .replace("{{plugin_id}}", &format!("com.author.{}", plugin_name));

        let file_path = target.join(file.path().file_name().unwrap_or_default());
        std::fs::write(&file_path, content)?;
        info!("Created: {:?}", file_path);
    }

    for subdir in dir.dirs() {
        let sub_target = target.join(subdir.path().file_name().unwrap_or_default());
        extract_template(subdir, &sub_target, plugin_name)?;
    }

    Ok(())
}
