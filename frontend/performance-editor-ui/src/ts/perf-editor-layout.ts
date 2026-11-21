import html from "../html/perf-editor-layout.html?raw";
import { PerformanceEditorElement } from "./perf-editor-element";

class PerformanceEditorLayout extends PerformanceEditorElement {
  constructor() {
    super(html);

    // Control Bar
    this.addEventListener("performance-editor-controls-mark-in", () => {
      console.log("Mark In!!!");
    });

    this.addEventListener("performance-editor-controls-seek-back", () => {
      console.log("Seek Back!!!");
    });

    this.addEventListener("performance-editor-controls-play-pause", (ev) => {
      console.log(ev.playing ? "Playing!!!" : "Paused!!!");
    });

    this.addEventListener("performance-editor-controls-seek-forward", () => {
      console.log("Seek Forward!!!");
    });

    this.addEventListener("performance-editor-controls-mark-out", () => {
      console.log("Mark Out!!!");
    });

    // Sidebar
    this.addEventListener("performance-editor-sidebar-export", () => {
      console.log("Export!!!");
    });
  }
}

customElements.define("performance-editor-layout", PerformanceEditorLayout);
