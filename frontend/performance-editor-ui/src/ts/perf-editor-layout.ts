import html from "../html/perf-editor-layout.html?raw";
import { PerformanceEditorElement } from "./perf-editor-element";

class PerformanceEditorLayout extends PerformanceEditorElement {
  constructor() {
    super(html);
  }
}

customElements.define("performance-editor-layout", PerformanceEditorLayout);
