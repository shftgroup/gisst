import html from "../html/perf-editor-timeline.html?raw";
import { PerformanceEditorElement } from "./perf-editor-element";

export class PerformanceEditorTimeline extends PerformanceEditorElement {
  constructor() {
    super(html);
  }
}
