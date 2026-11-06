import html from "../html/perf-editor-timeline.html?raw";

class PerformanceEditorTimeline extends HTMLElement {
  connectedCallback() {
    if (this.childElementCount > 0) {
      return;
    }

    const template = document.createElement("template");
    template.innerHTML = html;
    this.append(template.content.cloneNode(true));
  }
}

customElements.define("performance-editor-timeline", PerformanceEditorTimeline);
