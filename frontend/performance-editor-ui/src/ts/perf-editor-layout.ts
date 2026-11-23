import html from "../html/perf-editor-layout.html?raw";
import { PerformanceEditorControls } from "./perf-editor-controls";
import { PerformanceEditorElement } from "./perf-editor-element";
import { PerformanceEditorPlayer } from "./perf-editor-player";

class PerformanceEditorLayout extends PerformanceEditorElement {
  private player: PerformanceEditorPlayer;
  private controls: PerformanceEditorControls;

  constructor() {
    super(html);

    this.player = this.shadow.querySelector<PerformanceEditorPlayer>(
      "performance-editor-player",
    )!;
    this.controls = this.shadow.querySelector<PerformanceEditorControls>(
      "performance-editor-controls",
    )!;

    // Control Bar
    this.addEventListener("performance-editor-controls-mark-in", () => {
      console.log("Mark In!!!");
    });

    this.addEventListener("performance-editor-controls-seek-back", () => {
      this.player.seek_back();
      console.log("Seek Back!!!");
    });

    this.addEventListener("performance-editor-controls-play-pause", (ev) => {
      if (ev.playing) {
        void this.player.play();
      } else {
        this.player.pause();
      }
      console.log(ev.playing ? "Playing!!!" : "Paused!!!");
    });

    this.addEventListener("performance-editor-controls-seek-forward", () => {
      this.player.seek_forward();
      console.log("Seek Forward!!!");
    });

    this.addEventListener("performance-editor-controls-mark-out", () => {
      console.log("Mark Out!!!");
    });

    this.addEventListener("performance-editor-player-time-update", (e) => {
      // console.log(e.detail.currentTime());
      this.controls.update_timestamp(e.current_time);
    });

    // Sidebar
    this.addEventListener("performance-editor-sidebar-export", () => {
      console.log("Export!!!");
    });
  }
}

customElements.define("performance-editor-layout", PerformanceEditorLayout);
