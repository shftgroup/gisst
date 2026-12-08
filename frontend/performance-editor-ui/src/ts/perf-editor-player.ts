import html from "../html/perf-editor-player.html?raw";
import { PerformanceEditorElement } from "./perf-editor-element";

declare global {
  interface HTMLElementEventMap {
    "performance-editor-player-time-update": PerformanceEditorPlayerTimeUpdateEvent;
    "performance-editor-player-loaded": PerformanceEditorPlayerLoadedEvent;
  }
}

/**
 * An event emitted when the player has advanced to a new position.
 * @property {number} current_time - The current time of the video in seconds (as a double)
 * @property {number} progress - Fraction of the completion of the video (from 0-1)
 */
class PerformanceEditorPlayerTimeUpdateEvent extends Event {
  constructor(
    public readonly current_time: number,
    public readonly progress: number,
  ) {
    super("performance-editor-player-time-update", {
      bubbles: true,
      composed: true,
    });
  }
}

class PerformanceEditorPlayerEndedEvent extends Event {
  constructor() {
    super("performance-editor-player-ended", {
      bubbles: true,
      composed: true,
    });
  }
}

class PerformanceEditorPlayerLoadedEvent extends Event {
  constructor(public readonly video_duration: number) {
    super("performance-editor-player-loaded", {
      bubbles: true,
      composed: true,
    });
  }
}

export class PerformanceEditorPlayer extends PerformanceEditorElement {
  static observedAttributes = ["src"];
  private video: HTMLVideoElement;
  private canvas: HTMLCanvasElement;
  private seek_distance = 5;
  private is_playing = false;
  private _was_playing = false;

  constructor() {
    super(html);

    this.video = this.shadow.querySelector("#perf-editor-video-player")!;
    this.canvas = this.shadow.querySelector("#perf-editor-player-canvas")!;
  }

  connectedCallback() {
    // get video fps and frame count
    const context = this.canvas.getContext("2d");
    // const fps = this.shadow.querySelector<HTMLElement>("#fps-info")!;
    // const frame_info = this.shadow.querySelector<HTMLElement>("#frame-info")!;
    // let start_time = 0;
    // let start_frames: number | null;

    // const reset_fps = () => {
    //   start_frames = null;
    // };
    // this.video.addEventListener("play", reset_fps);
    // this.video.addEventListener("seeked", reset_fps);

    // Set canvas dimensions
    this.video.addEventListener("loadedmetadata", () => {
      this.canvas.width = this.video.videoWidth;
      this.canvas.height = this.video.videoHeight;
      this.is_playing = false;
      this.dispatchEvent(
        new PerformanceEditorPlayerLoadedEvent(this.video.duration),
      );
    });

    // canvas drawing loop for video frames
    const update_canvas = (
      _now: number,
      metadata: VideoFrameCallbackMetadata,
    ) => {
      context?.drawImage(
        this.video,
        0,
        0,
        this.canvas.width,
        this.canvas.height,
      );

      // if (start_frames === null) {
      //   start_frames = metadata.presentedFrames;
      //   start_time = metadata.mediaTime;
      // } else {
      // const frames = metadata.presentedFrames - start_frames;
      // const seconds = metadata.mediaTime - start_time;
      // fps.innerText = (seconds > 0 ? frames / seconds : 0).toString();
      // }

      this.dispatchEvent(
        new PerformanceEditorPlayerTimeUpdateEvent(
          metadata.mediaTime,
          metadata.mediaTime / this.video.duration,
        ),
      );

      // frame_info.innerText = metadata.presentedFrames.toString();
      this.video.requestVideoFrameCallback(update_canvas);
    };
    this.video.requestVideoFrameCallback(update_canvas);

    this.video.addEventListener("ended", () => {
      this.is_playing = false;
      this.dispatchEvent(new PerformanceEditorPlayerEndedEvent());
    });
  }

  async play() {
    await this.video.play();
    this.is_playing = true;
  }

  attributeChangedCallback(
    name: string,
    _old_value: string | null,
    new_value: string | null,
  ) {
    if (name === "src") this.video.src = new_value ?? "";
  }

  pause() {
    this.video.pause();
    this.is_playing = false;
  }

  async seek_end() {
    this.video.currentTime = this.video.duration - 0.001;
    // We need this so it actually reaches the end
    await this.video.play();
    this.is_playing = false;
  }

  async seek_to(playhead_pos: number) {
    if (playhead_pos === 1) await this.seek_end();
    else this.video.currentTime = playhead_pos * this.video.duration;
  }

  async seek_forward() {
    if (this.video.currentTime + this.seek_distance >= this.video.duration)
      await this.seek_end();
    else this.video.currentTime += this.seek_distance;
  }

  seek_back() {
    this.video.currentTime -= this.seek_distance;
  }

  get current_time() {
    return this.video.currentTime;
  }

  get playing() {
    return this.is_playing;
  }

  set was_playing(playing: boolean) {
    this._was_playing = playing;
  }

  get was_playing() {
    return this._was_playing;
  }
}
