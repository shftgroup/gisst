import styles from "../css/gisst-Performance-editor.css?inline";

// Initialise styles
const STYLE_SHEET = new CSSStyleSheet();
STYLE_SHEET.replaceSync(styles);

export class PerformanceEditorElement extends HTMLElement {
  protected shadow: ShadowRoot;

  constructor(html: string) {
    super();

    this.shadow = this.attachShadow({ mode: "open" });
    this.shadow.adoptedStyleSheets = [STYLE_SHEET];

    const template = document.createElement("template");
    template.innerHTML = html;

    const fragment = document.importNode(template.content, true);
    this.shadow.appendChild(fragment);
  }
}

/**
 * Parses a raw SVG string and sets it as the button's icon.
 * @param raw_icon - A raw SVG string.
 * @param button - The HTML button element to add the SVG (icon) to.
 * @returns the created and added SVG element.
 */
export function set_button_icon(raw_icon: string, button: HTMLButtonElement) {
  const parser = new DOMParser();
  const icon = parser.parseFromString(
    raw_icon,
    "image/svg+xml",
  ).documentElement;
  button.replaceChildren(icon);

  return icon;
}
