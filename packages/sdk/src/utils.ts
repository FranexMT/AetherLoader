/**
 * Tagged template literal for CSS — provides editor highlighting.
 * @example const styles = css`.my-class { color: red; }`;
 */
export function css(strings: TemplateStringsArray, ...values: unknown[]): string {
  return strings.reduce((result, str, i) => result + str + (values[i] ?? ''), '');
}

/**
 * Tagged template literal for HTML — provides editor highlighting.
 * @example const markup = html`<div class="my-class">Hello</div>`;
 */
export function html(strings: TemplateStringsArray, ...values: unknown[]): string {
  return strings.reduce((result, str, i) => result + str + (values[i] ?? ''), '');
}

/**
 * Wait for a DOM element to appear, with timeout.
 */
export async function waitForElement<T extends Element>(
  selector: string,
  options: { timeout?: number; root?: Element | Document } = {},
): Promise<T | null> {
  const { timeout = 5000, root = document } = options;

  const existing = root.querySelector<T>(selector);
  if (existing) return existing;

  return new Promise((resolve) => {
    const observer = new MutationObserver(() => {
      const el = root.querySelector<T>(selector);
      if (el) {
        observer.disconnect();
        clearTimeout(timer);
        resolve(el);
      }
    });

    observer.observe(root, { childList: true, subtree: true });

    const timer = setTimeout(() => {
      observer.disconnect();
      resolve(null);
    }, timeout);
  });
}
