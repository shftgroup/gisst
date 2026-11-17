import html from "../html/perf-editor-controls.html?raw";
import in_out_icon_raw from "../img/performance-point.svg?raw";
import rewind_icon_raw from "../img/performance-rewind.svg?raw";
import play_icon_raw from "../img/performance-play.svg?raw";
import pause_icon_raw from "../img/performance-pause.svg?raw";
import fast_forward_icon_raw from "../img/performance-fast-forward.svg?raw";
import { set_button_icon, PerformanceEditorElement } from "./perf-editor-element";

class PerformanceEditorControls extends PerformanceEditorElement {
  private in_button: HTMLButtonElement;
  private seek_back_button: HTMLButtonElement;
  private play_pause_button: HTMLButtonElement;
  private seek_forward_button: HTMLButtonElement;
  private out_button: HTMLButtonElement;
  private playing_value = false;

  constructor() {
    super(html);

    this.in_button = this.shadow.querySelector<HTMLButtonElement>(
      "#perf-editor-control-in",
    )!;
    this.seek_back_button = this.shadow.querySelector<HTMLButtonElement>(
      "#perf-editor-control-seek-back",
    )!;
    this.play_pause_button = this.shadow.querySelector<HTMLButtonElement>(
      "#perf-editor-control-play-pause",
    )!;
    this.seek_forward_button = this.shadow.querySelector<HTMLButtonElement>(
      "#perf-editor-control-seek-forward",
    )!;
    this.out_button = this.shadow.querySelector<HTMLButtonElement>(
      "#perf-editor-control-out",
    )!;

    const in_icon = set_button_icon(in_out_icon_raw, this.in_button);
    const seek_back_icon = set_button_icon(rewind_icon_raw, this.seek_back_button);
    const play_icon = set_button_icon(play_icon_raw, this.play_pause_button);
    const seek_forward_icon = set_button_icon(
      fast_forward_icon_raw,
      this.seek_forward_button,
    );
    const out_icon = set_button_icon(in_out_icon_raw, this.out_button);

    in_icon.classList.add("gisst-Performance-editor-in");
    seek_back_icon.classList.add("gisst-Performance-editor-seek-back");
    play_icon.classList.add("gisst-Performance-editor-play");
    seek_forward_icon.classList.add("gisst-Performance-editor-seek-forward");
    out_icon.classList.add("gisst-Performance-editor-out");

    this.playing = this.playing_value;

    this.play_pause_button.addEventListener("click", () => {
      this.playing = !this.playing;
    });
  }

  get playing() {
    return this.playing_value;
  }

  set playing(value: boolean) {
    if (!value) {
      const play_icon = set_button_icon(play_icon_raw, this.play_pause_button);
      play_icon.classList.add("gisst-Performance-editor-play");
    } else {
      const pause_icon = set_button_icon(pause_icon_raw, this.play_pause_button);
      pause_icon.classList.add("gisst-Performance-editor-pause");
    }

    this.playing_value = value;
    this.play_pause_button.setAttribute("aria-label", value ? "Pause" : "Play");
  }
}

customElements.define("performance-editor-controls", PerformanceEditorControls);
