import html from "../html/perf-editor-timeline.html?raw";
import { PerformanceEditorElement } from "./perf-editor-element";

class PerformanceEditorTimeline extends PerformanceEditorElement {
  constructor() {
    super(html);
  }
}

customElements.define("performance-editor-timeline", PerformanceEditorTimeline);
