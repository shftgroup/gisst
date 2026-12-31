import html from "../html/perf-editor-layout.html?raw";
import { PerformanceEditorControls } from "./perf-editor-controls";
import { PerformanceEditorElement } from "./perf-editor-element";
import { PerformanceEditorPlayer } from "./perf-editor-player";
import { PerformanceEditorTimeline } from "./perf-editor-timeline";
import { PerformanceEditorSidebar } from "./perf-editor-sidebar";

export interface Replay {
  replay_id: string;
  replay_name: string;
  replay_description: string;
  instance_id: string;
  creator_id: string;
  replay_forked_from?: string;
  file_id: string;
  created_on: Date;
  hidden: boolean;
  video_id?: string;
}

export interface Work {
  work_id: string;
  work_name: string;
  work_platform: string;
  work_version: string;
  work_derived_from?: string;
}

interface Instance {
  instance_id: string;
  work_id: string;
  environment_id: string;
  instance_config?: object;
  created_on: Date;
  derived_from_instance?: string;
  derived_from_state?: string;
  creator_id?: string;
}

interface FullInstance {
  info: Instance;
  work: Work;
}

export class PerformanceEditorLayout extends PerformanceEditorElement {
  static observedAttributes = ["replay-id"];
  private _replay?: Replay;
  private _work?: Work;
  private player: PerformanceEditorPlayer;
  private controls: PerformanceEditorControls;
  private timeline: PerformanceEditorTimeline;
  private sidebar: PerformanceEditorSidebar;

  constructor() {
    super(html);

    this.player = this.shadow.querySelector("performance-editor-player")!;
    this.controls = this.shadow.querySelector("performance-editor-controls")!;
    this.timeline = this.shadow.querySelector("performance-editor-timeline")!;
    this.sidebar = this.shadow.querySelector("performance-editor-sidebar")!;

    // Control Bar
    this.addEventListener("performance-editor-controls-mark-in", () => {
      this.timeline.set_segment_in(this.timeline.playhead_pos);
      console.log("Mark In!!!");
    });

    this.addEventListener("performance-editor-controls-mark-out", () => {
      this.timeline.set_segment_out(this.timeline.playhead_pos);
      console.log("Mark Out!!!");
    });

    this.addEventListener("performance-editor-controls-seek-back", () => {
      this.player.seek_back();
      console.log("Seek Back!!!");
    });

    this.addEventListener("performance-editor-controls-seek-forward", () => {
      void this.player.seek_forward();
      console.log("Seek Forward!!!");
    });

    this.addEventListener("performance-editor-controls-seek-start", () => {
      console.log("seek start");
      void this.player.seek_to(0);
    });

    // help me
    this.addEventListener("performance-editor-controls-seek-end", () => {
      void this.player.seek_to(1);
    });

    this.addEventListener("performance-editor-controls-play-pause", () => {
      if (!this.player.playing) {
        void this.player.play();
        this.controls.update_play_btn(true);
      } else {
        this.player.pause();
        this.controls.update_play_btn(false);
      }
    });

    this.addEventListener("performance-editor-player-time-update", (ev) => {
      // console.log(e.detail.currentTime());
      this.timeline.playhead_pos = ev.progress;
      this.timeline.playback_timestamp = ev.current_time;
    });

    this.addEventListener("performance-editor-player-ended", () => {
      console.log("ended");
      console.log(this.player.playing);
      this.controls.update_play_btn(this.player.playing);
    });

    // Timeline
    this.addEventListener("performance-editor-timeline-seek", (e) => {
      // console.log("clicked at: ", e.playhead_pos);
      void this.player.seek_to(e.playhead_pos);
    });

    this.addEventListener("performance-editor-timeline-drag", () => {
      // pause video if it was unpaused before a drag event
      console.log("drag");
      this.player.was_playing = this.player.playing;
      if (this.player.was_playing) {
        this.player.pause();
      }
    });
    this.addEventListener("performance-editor-timeline-release", () => {
      console.log("release");
      if (this.player.was_playing) {
        this.player.was_playing = false;
        void this.player.play();
      }
    });

    // Sidebar
    this.addEventListener(
      "performance-editor-timeline-segment-duration-update",
      (ev) => {
        console.log("hello hello");
        this.sidebar.segment_duration = ev.segment_duration;
      },
    );

    this.addEventListener("performance-editor-sidebar-export", () => {
      console.log("Export!!!");
    });
  }

  connectedCallback() {
    // when ready, pass video duration to controls and timeline
    this.addEventListener("performance-editor-player-loaded", (e) => {
      this.timeline.duration = e.video_duration;
    });
  }

  attributeChangedCallback(name: string, old_value: string, new_value: string) {
    if (name === "replay-id" && old_value !== new_value) {
      void this.#fetch_replay_info(new_value);
    }
  }

  async #fetch_replay_info(replay_id: string) {
    // TODO: Surface API request fail somewhere in ui?
    const replay_info = (await (
      await fetch(`/replays/${replay_id}`)
    ).json()) as Replay;
    const instance_info = (await (
      await fetch(`/instances/${replay_info.instance_id}`)
    ).json()) as FullInstance;

    this.replay = replay_info;
    this.work = instance_info.work;
  }

  set replay(replay: Replay) {
    this._replay = replay;
    this.sidebar.update_original_replay(this._replay);
  }

  set work(work: Work) {
    this._work = work;
    this.sidebar.update_game_data(this._work);
  }
}
