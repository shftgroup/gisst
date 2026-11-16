import html from "../html/perf-editor-sidebar.html?raw";
import { PerformanceEditorElement } from "./perf-editor-element";

class PerformanceEditorSidebar extends PerformanceEditorElement {
  constructor() {
    super(html);
  }
}

customElements.define("performance-editor-sidebar", PerformanceEditorSidebar);
