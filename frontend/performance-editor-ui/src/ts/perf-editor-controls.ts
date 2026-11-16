import html from "../html/perf-editor-controls.html?raw";
import { PerformanceEditorElement } from "./perf-editor-element";

class PerformanceEditorControls extends PerformanceEditorElement {
  constructor() {
    super(html);
  }
}

customElements.define("performance-editor-controls", PerformanceEditorControls);
