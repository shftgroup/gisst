import html from "../html/perf-editor-player.html?raw";
import { PerformanceEditorElement } from "./perf-editor-element";

class PerformanceEditorPlayer extends PerformanceEditorElement {
  constructor() {
    super(html);
  }
}

customElements.define("performance-editor-player", PerformanceEditorPlayer);
