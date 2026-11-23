import html from "../html/perf-editor-player.html?raw";
import { PerformanceEditorElement } from "./perf-editor-element";

declare global {
  interface HTMLElementEventMap {
    "performance-editor-player-time-update": PerformanceEditorPlayerTimeUpdateEvent;
  }
}

class PerformanceEditorPlayerTimeUpdateEvent extends Event {
  constructor(public readonly current_time: number) {
    super("performance-editor-player-time-update", {
      bubbles: true,
      composed: true,
    });
  }
}

export class PerformanceEditorPlayer extends PerformanceEditorElement {
  private video: HTMLVideoElement;
  private canvas: HTMLCanvasElement;
  private seek_distance = 15;

  constructor() {
    super(html);

    this.video = this.shadow.querySelector<HTMLVideoElement>(
      "#perf-editor-video-player",
    )!;
    this.canvas = this.shadow.querySelector<HTMLCanvasElement>(
      "#perf-editor-player-canvas",
    )!;
  }

  connectedCallback() {
    const context = this.canvas.getContext("2d");
    const fps = this.shadow.querySelector("#fps-info") as HTMLElement;
    const frame_info = this.shadow.querySelector("#frame-info") as HTMLElement;
    let start_time = 0;
    let start_frames: number | null;

    const reset_fps = () => {
      start_frames = null;
    };
    this.video.addEventListener("play", reset_fps);
    this.video.addEventListener("seeked", reset_fps);

    // canvas drawing loop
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

      if (start_frames === null) {
        start_frames = metadata.presentedFrames;
        start_time = metadata.mediaTime;
      } else {
        const frames = metadata.presentedFrames - start_frames;
        const seconds = metadata.mediaTime - start_time;
        fps.innerText = (seconds > 0 ? frames / seconds : 0).toString();
      }

      this.dispatchEvent(
        new PerformanceEditorPlayerTimeUpdateEvent(metadata.mediaTime),
      );

      console.log(metadata.mediaTime);
      frame_info.innerText = metadata.presentedFrames.toString();
      this.video.requestVideoFrameCallback(update_canvas);
    };
    this.video.requestVideoFrameCallback(update_canvas);
  }

  async play() {
    await this.video.play();
  }

  pause() {
    this.video.pause();
  }

  seek_forward() {
    this.video.currentTime += this.seek_distance;
  }

  seek_back() {
    this.video.currentTime -= this.seek_distance;
  }
}

customElements.define("performance-editor-player", PerformanceEditorPlayer);
