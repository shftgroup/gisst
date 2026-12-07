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

interface PerfTrimReq {
  name: string;
  description: string;
  segment_in: number;
  segment_out: number;
}

type PerfTrimReqValidation =
  "ok" | "invalid_name" | "invalid_description" | "invalid_segment";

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
    });

    this.addEventListener("performance-editor-controls-mark-out", () => {
      this.timeline.set_segment_out(this.timeline.playhead_pos);
    });

    this.addEventListener("performance-editor-controls-seek-back", () => {
      this.player.seek_back();
    });

    this.addEventListener("performance-editor-controls-seek-forward", () => {
      void this.player.seek_forward();
    });

    this.addEventListener("performance-editor-controls-seek-start", () => {
      void this.player.seek_to(0);
    });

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

    this.addEventListener("performance-editor-controls-mute", () => {
      this.player.toggle_mute();
      console.log("muted: ", this.player.muted);
    });

    this.addEventListener("performance-editor-controls-volume", (e) => {
      this.player.volume = e.volume;
    });

    this.addEventListener("performance-editor-player-time-update", (ev) => {
      this.timeline.playhead_pos = ev.progress;
      this.timeline.playback_timestamp = ev.current_time;
    });

    this.addEventListener("performance-editor-player-ended", () => {
      this.controls.update_play_btn(this.player.playing);
    });

    // Timeline
    this.addEventListener("performance-editor-timeline-seek", (e) => {
      void this.player.seek_to(e.playhead_pos);
    });

    this.addEventListener("performance-editor-timeline-drag", () => {
      // pause video if it was unpaused before a drag event
      this.player.was_playing = this.player.playing;
      if (this.player.was_playing) {
        this.player.pause();
      }
    });
    this.addEventListener("performance-editor-timeline-release", () => {
      if (this.player.was_playing) {
        this.player.was_playing = false;
        void this.player.play();
      }
    });

    // Sidebar
    this.addEventListener(
      "performance-editor-timeline-segment-duration-update",
      (ev) => {
        this.sidebar.segment_duration = ev.segment_duration;
      },
    );

    this.addEventListener("performance-editor-sidebar-export", () => {
      this.#export();
    });
  }

  connectedCallback() {
    // when ready, display video duration on the timeline
    this.addEventListener("performance-editor-player-loaded", (e) => {
      this.timeline.video_duration = e.video_duration;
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

  get #trim_request() {
    const segments = this.timeline.segments;
    if (segments.length < 0) {
      return null;
    }
    // TODO: Make it work for more than one segment?
    const segment_in = segments[0].segment_in;
    const segment_out = segments[0].segment_out;

    const request: PerfTrimReq = {
      name: this.sidebar.name.trim(),
      description: this.sidebar.description.trim(),
      segment_in,
      segment_out,
    };

    return request;
  }

  #validate_trim_request(request: PerfTrimReq): PerfTrimReqValidation {
    if (request.name.length <= 0) return "invalid_name";
    if (request.description.length <= 0) return "invalid_description";
    if (
      request.segment_in < 0 ||
      request.segment_in >= 1 ||
      request.segment_out <= 0 ||
      request.segment_out > 1 ||
      request.segment_in >= request.segment_out
    )
      return "invalid_segment";

    return "ok";
  }

  #export() {
    if (!this._replay) {
      alert("Replay data not loaded from API.");
      return;
    }
    if (this.#trim_request === null) {
      alert("Please create a segment before exporting.");
      return;
    }

    const validation = this.#validate_trim_request(this.#trim_request);
    if (validation !== "ok") {
      alert(`Trim request invalid: ${validation}`);
      return;
    }

    const export_card = this.sidebar.create_progress_card();
    export_card.title = this.#trim_request.name;

    alert(
      `POST /replay/${this._replay.replay_id}/trim\n\n${JSON.stringify(this.#trim_request, null, 2)}`,
    );
    // TODO: Make API request to backend
  }
}
