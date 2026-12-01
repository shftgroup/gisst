import html from "../html/perf-editor-controls.html?raw";
import seek_start_icon_raw from "../img/performance-seek-start.svg?raw";
import in_out_icon_raw from "../img/performance-point.svg?raw";
import rewind_icon_raw from "../img/performance-rewind.svg?raw";
import play_icon_raw from "../img/performance-play.svg?raw";
import pause_icon_raw from "../img/performance-pause.svg?raw";
import fast_forward_icon_raw from "../img/performance-fast-forward.svg?raw";
import seek_end_icon_raw from "../img/performance-seek-end.svg?raw";
import {
  set_button_icon,
  PerformanceEditorElement,
} from "./perf-editor-element";

declare global {
  interface HTMLElementEventMap {
    "performance-editor-controls-seek-start": PerformanceEditorControlsSeekStartEvent;
    "performance-editor-controls-mark-in": PerformanceEditorControlsMarkInEvent;
    "performance-editor-controls-seek-back": PerformanceEditorControlsSeekBackEvent;
    "performance-editor-controls-play-pause": PerformanceEditorControlsPlayPauseEvent;
    "performance-editor-controls-seek-forward": PerformanceEditorControlsSeekForwardEvent;
    "performance-editor-controls-mark-out": PerformanceEditorControlsMarkOutEvent;
    "performance-editor-controls-seek-end": PerformanceEditorControlsSeekEndEvent;
  }
}

class PerformanceEditorControlsSeekStartEvent extends Event {
  constructor() {
    super("performance-editor-controls-seek-start", {
      bubbles: true,
      composed: true,
    });
  }
}

class PerformanceEditorControlsMarkInEvent extends Event {
  constructor() {
    super("performance-editor-controls-mark-in", {
      bubbles: true,
      composed: true,
    });
  }
}

class PerformanceEditorControlsSeekBackEvent extends Event {
  constructor() {
    super("performance-editor-controls-seek-back", {
      bubbles: true,
      composed: true,
    });
  }
}

class PerformanceEditorControlsPlayPauseEvent extends Event {
  constructor() {
    super("performance-editor-controls-play-pause", {
      bubbles: true,
      composed: true,
    });
  }
}

class PerformanceEditorControlsSeekForwardEvent extends Event {
  constructor() {
    super("performance-editor-controls-seek-forward", {
      bubbles: true,
      composed: true,
    });
  }
}

class PerformanceEditorControlsMarkOutEvent extends Event {
  constructor() {
    super("performance-editor-controls-mark-out", {
      bubbles: true,
      composed: true,
    });
  }
}

class PerformanceEditorControlsSeekEndEvent extends Event {
  constructor() {
    super("performance-editor-controls-seek-end", {
      bubbles: true,
      composed: true,
    });
  }
}

export class PerformanceEditorControls extends PerformanceEditorElement {
  private seek_start_button: HTMLButtonElement;
  private in_button: HTMLButtonElement;
  private seek_back_button: HTMLButtonElement;
  private play_pause_button: HTMLButtonElement;
  private seek_forward_button: HTMLButtonElement;
  private out_button: HTMLButtonElement;
  private seek_end_button: HTMLButtonElement;
  private timestamp: HTMLElement;

  constructor() {
    super(html);

    this.seek_start_button = this.shadow.querySelector(
      "#perf-editor-seek-start",
    )!;
    this.seek_end_button = this.shadow.querySelector("#perf-editor-seek-end")!;
    this.in_button = this.shadow.querySelector("#perf-editor-control-in")!;
    this.seek_back_button = this.shadow.querySelector(
      "#perf-editor-control-seek-back",
    )!;
    this.play_pause_button = this.shadow.querySelector(
      "#perf-editor-control-play-pause",
    )!;
    this.seek_forward_button = this.shadow.querySelector(
      "#perf-editor-control-seek-forward",
    )!;
    this.out_button = this.shadow.querySelector("#perf-editor-control-out")!;
    this.timestamp = this.shadow.querySelector(
      "#perf-editor-control-timestamp",
    )!;

    set_button_icon(seek_start_icon_raw, this.seek_start_button);
    set_button_icon(seek_end_icon_raw, this.seek_end_button);
    set_button_icon(in_out_icon_raw, this.in_button);
    set_button_icon(rewind_icon_raw, this.seek_back_button);
    set_button_icon(play_icon_raw, this.play_pause_button);
    set_button_icon(fast_forward_icon_raw, this.seek_forward_button);
    set_button_icon(in_out_icon_raw, this.out_button);

    this.seek_start_button.addEventListener("click", () => {
      this.dispatchEvent(new PerformanceEditorControlsSeekStartEvent());
    });
    this.seek_end_button.addEventListener("click", () => {
      this.dispatchEvent(new PerformanceEditorControlsSeekEndEvent());
    });
    this.in_button.addEventListener("click", () => {
      this.dispatchEvent(new PerformanceEditorControlsMarkInEvent());
    });
    this.seek_back_button.addEventListener("click", () => {
      this.dispatchEvent(new PerformanceEditorControlsSeekBackEvent());
    });

    this.play_pause_button.addEventListener("click", () => {
      this.dispatchEvent(new PerformanceEditorControlsPlayPauseEvent());
    });

    this.seek_forward_button.addEventListener("click", () => {
      this.dispatchEvent(new PerformanceEditorControlsSeekForwardEvent());
    });
    this.out_button.addEventListener("click", () => {
      this.dispatchEvent(new PerformanceEditorControlsMarkOutEvent());
    });
  }

  update_play_btn(playing: boolean) {
    if (!playing) {
      set_button_icon(play_icon_raw, this.play_pause_button);
    } else {
      set_button_icon(pause_icon_raw, this.play_pause_button);
    }
    this.play_pause_button.setAttribute(
      "aria-label",
      playing ? "Pause" : "Play",
    );
  }

  update_timestamp(currentTime: number) {
    // convert to 00:00:00 format
    const date = new Date(0);
    date.setSeconds(Math.round(currentTime));
    const timestamp = date.toISOString().substring(11, 19);

    this.timestamp.textContent = timestamp;
  }
}
