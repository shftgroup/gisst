import html from "../html/perf-editor-timeline.html?raw";
import { PerformanceEditorElement } from "./perf-editor-element";
import { PerformanceEditorSegment } from "./perf-editor-segment";

declare global {
  interface HTMLElementEventMap {
    "performance-editor-timeline-seek": PerformanceEditorTimelineSeekEvent;
  }
}

/**
 * An event emitted when the timeline is seeked to a new position.
 * @property {number} playhead_pos - The position of the playhead as a fraction from 0-1.
 */
class PerformanceEditorTimelineSeekEvent extends Event {
  constructor(public readonly playhead_pos: number) {
    super("performance-editor-timeline-seek", {
      bubbles: true,
      composed: true,
    });
  }
}

export class PerformanceEditorTimeline extends PerformanceEditorElement {
  private timeline: HTMLElement;
  private playhead: HTMLElement;
  private _playhead_pos = 0;
  private segments: PerformanceEditorSegment[];
  private _playback_timestamp: HTMLElement;
  private _duration_timestamp: HTMLElement;
  private timestamp_in: HTMLElement;
  private timestamp_out: HTMLElement;
  private _duration!: number;

  constructor() {
    super(html);

    this.timeline = this.shadow.querySelector<HTMLElement>("#timeline-bar")!;
    this.playhead =
      this.shadow.querySelector<HTMLElement>("#timeline-playhead")!;
    this.playhead_pos = 0;

    // TODO: Remove hardcoded segment
    const segment = new PerformanceEditorSegment();
    this.segments = [segment];
    this.timeline.appendChild(this.segments[0]);

    this._playback_timestamp = this.shadow.querySelector<HTMLElement>(
      "#timeline-playback-timestamp",
    )!;
    this._duration_timestamp = this.shadow.querySelector<HTMLElement>(
      "#timeline-video-duration",
    )!;
    this.timestamp_in = this.shadow.querySelector<HTMLElement>(
      "#timeline-timestamp-in",
    )!;
    this.timestamp_out = this.shadow.querySelector<HTMLElement>(
      "#timeline-timestamp-out",
    )!;
  }

  connectedCallback() {
    // handle playhead dragging
    let grabbing = false;
    this.timeline.addEventListener("pointerdown", (e) => {
      this.playhead.setPointerCapture(e.pointerId);
      this.move_playhead(e);
      grabbing = true;
    });

    this.playhead.addEventListener("pointermove", (e) => {
      if (!grabbing) return;
      e.preventDefault();
      this.move_playhead(e);
    });

    this.playhead.addEventListener("pointerup", (e) => {
      this.playhead.releasePointerCapture(e.pointerId);
      grabbing = false;
    });
  }

  set duration(duration: number) {
    this._duration = duration;
    const timestamp = this.#format_timestamp(duration);
    this._duration_timestamp.textContent = timestamp;
    this.timestamp_out.textContent = timestamp;
  }

  set playback_timestamp(currentTime: number) {
    this._playback_timestamp.textContent = this.#format_timestamp(currentTime);
  }

  set_timestamp_in(pos: number) {
    const seconds = pos * this._duration;
    this.timestamp_in.textContent = this.#format_timestamp(seconds);
  }

  set_timestamp_out(pos: number) {
    const seconds = pos * this._duration;
    this.timestamp_out.textContent = this.#format_timestamp(seconds);
  }

  #format_timestamp(seconds: number) {
    // convert 0-1 position value to seconds, then format to 00:00:00
    const date = new Date(0);
    date.setSeconds(Math.round(seconds));
    const timestamp = date.toISOString().substring(11, 19);
    return timestamp;
  }

  move_playhead(e: PointerEvent) {
    const rect = this.timeline.getBoundingClientRect();
    this.playhead_pos =
      (e.clientX - rect.left - this.timeline.clientLeft) /
      this.timeline.clientWidth;
    this.dispatchEvent(
      new PerformanceEditorTimelineSeekEvent(this.playhead_pos),
    );
  }

  get playhead_pos(): number {
    return this._playhead_pos;
  }

  set playhead_pos(playhead_pos: number) {
    const pos = Math.min(1, Math.max(0, playhead_pos));
    this._playhead_pos = pos;
    this.playhead.style.left = `${pos * 100}%`;
  }

  set_segment_in(segment_no: number, segment_in: number) {
    this.segments[segment_no].setAttribute("in", String(segment_in));
    this.set_timestamp_in(segment_in);
    this.set_timestamp_out(this.segments[segment_no].segment_out);
  }

  set_segment_out(segment_no: number, segment_out: number) {
    this.segments[segment_no].setAttribute("out", String(segment_out));
    this.set_timestamp_out(segment_out);
    this.set_timestamp_in(this.segments[segment_no].segment_in);
  }
}
