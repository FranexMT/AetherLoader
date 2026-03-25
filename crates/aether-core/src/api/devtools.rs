/// Chrome DevTools integration.
pub const DEVTOOLS_PORT: u16 = 8315;

pub fn get_devtools_url() -> String {
    format!("http://localhost:{}", DEVTOOLS_PORT)
}

pub fn open_devtools() {
    // On Windows, open the browser to the DevTools URL
    #[cfg(target_os = "windows")]
    {
        let url = get_devtools_url();
        let _ = std::process::Command::new("cmd")
            .args(["/C", "start", &url])
            .spawn();
    }
}
