import html from "../html/perf-editor-layout.html?raw";
import { PerformanceEditorControls } from "./perf-editor-controls";
import { PerformanceEditorElement } from "./perf-editor-element";
import { PerformanceEditorPlayer } from "./perf-editor-player";
import { PerformanceEditorSidebar } from "./perf-editor-sidebar";

export interface Replay {
  replay_id: string;
  replay_name: string;
  replay_description: string;
  replay_forked_from?: string;
}

export interface Work {
  work_id: string;
  work_name: string;
  work_platform: string;
  work_version: string;
  work_derived_from?: string;
}

class PerformanceEditorLayout extends PerformanceEditorElement {
  replay: Replay;
  work: Work;
  private player: PerformanceEditorPlayer;
  private controls: PerformanceEditorControls;
  private sidebar: PerformanceEditorSidebar;

  constructor() {
    super(html);

    this.replay = {
      replay_id: "f0e5cf2f-fded-4d88-91b1-e04ed46962c0",
      replay_name: "Dummy Data Name",
      replay_description: "Dummy Data Description",
    };

    this.work = {
      work_id: "3e7be7ac-eb25-4d5c-83de-3076e0374dea",
      work_name: "Dummy Data Name",
      work_version: "1.0",
      work_platform: "Dummy Data Platform",
    };

    this.player = this.shadow.querySelector<PerformanceEditorPlayer>(
      "performance-editor-player",
    )!;
    this.controls = this.shadow.querySelector<PerformanceEditorControls>(
      "performance-editor-controls",
    )!;
    this.sidebar = this.shadow.querySelector<PerformanceEditorSidebar>(
      "performance-editor-sidebar",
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

    this.addEventListener("performance-editor-player-time-update", (ev) => {
      // console.log(e.detail.currentTime());
      this.controls.update_timestamp(ev.current_time);
    });

    // Sidebar
    this.sidebar.update_original_replay(this.replay);
    this.sidebar.update_game_data(this.work);

    this.addEventListener("performance-editor-sidebar-export", () => {
      console.log("Export!!!");
    });
  }
}

customElements.define("performance-editor-layout", PerformanceEditorLayout);
