import html from "../html/perf-editor-layout.html?raw";

class PerformanceEditorLayout extends HTMLElement {
  connectedCallback() {
    if (this.childElementCount > 0) {
      return;
    }

    const template = document.createElement("template");
    template.innerHTML = html;
    this.append(template.content.cloneNode(true));
  }
}

customElements.define("performance-editor-layout", PerformanceEditorLayout);
