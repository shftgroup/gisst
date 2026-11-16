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
