import html from "../html/perf-editor-timeline.html?raw";
import { PerformanceEditorElement } from "./perf-editor-element";
import { PerformanceEditorSegment } from "./perf-editor-segment";
import { format_timestamp } from "./utils";

declare global {
  interface HTMLElementEventMap {
    "performance-editor-timeline-seek": PerformanceEditorTimelineSeekEvent;
    "performance-editor-timeline-segment-duration-update": PerformanceEditorTimelineSegmentDurationUpdateEvent;
    "performance-editor-timeline-drag": PerformanceEditorTimelineDragEvent;
    "performance-editor-timeline-release": PerformanceEditorTimelineReleaseEvent;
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

class PerformanceEditorTimelineSegmentDurationUpdateEvent extends Event {
  constructor(public readonly segment_duration: number) {
    super("performance-editor-timeline-segment-duration-update", {
      bubbles: true,
      composed: true,
    });
  }
}

class PerformanceEditorTimelineDragEvent extends Event {
  constructor() {
    super("performance-editor-timeline-drag", {
      bubbles: true,
      composed: true,
    });
  }
}

class PerformanceEditorTimelineReleaseEvent extends Event {
  constructor() {
    super("performance-editor-timeline-release", {
      bubbles: true,
      composed: true,
    });
  }
}

export class PerformanceEditorTimeline extends PerformanceEditorElement {
  private timeline: HTMLElement;
  private playhead: HTMLElement;
  private _playhead_pos = 0;
  // @ts-expect-error: will be used when we handle many segments
  private segments: PerformanceEditorSegment[];
  private _selected_segment: PerformanceEditorSegment;
  private _playback_timestamp: HTMLElement;
  private _duration_timestamp: HTMLElement;
  private timestamp_in: HTMLElement;
  private timestamp_out: HTMLElement;
  private _duration: number = 0;

  constructor() {
    super(html);

    this.timeline = this.shadow.querySelector<HTMLElement>("#timeline-track")!;
    this.playhead =
      this.shadow.querySelector<HTMLElement>("#timeline-playhead")!;

    // TODO: Remove hardcoded segment
    this._selected_segment = new PerformanceEditorSegment();
    this.segments = [this._selected_segment];
    this.timeline.appendChild(this._selected_segment);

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

    this.playhead_pos = 0;
    this.duration = 0;
  }

  connectedCallback() {
    // handle playhead dragging
    let grabbing = false;
    this.timeline.addEventListener("pointerdown", (e) => {
      this.playhead.setPointerCapture(e.pointerId);
      this.move_playhead(e);
      grabbing = true;
      this.dispatchEvent(new PerformanceEditorTimelineDragEvent());
    });

    this.playhead.addEventListener("pointermove", (e) => {
      if (!grabbing) return;
      e.preventDefault();
      this.move_playhead(e);
    });

    this.playhead.addEventListener("pointerup", (e) => {
      this.playhead.releasePointerCapture(e.pointerId);
      grabbing = false;
      this.dispatchEvent(new PerformanceEditorTimelineReleaseEvent());
    });
  }

  set duration(duration: number) {
    this._duration = duration;
    const timestamp = format_timestamp(duration);
    this._duration_timestamp.textContent = timestamp;
    this.timestamp_out.textContent = timestamp;
  }

  set playback_timestamp(currentTime: number) {
    this._playback_timestamp.textContent = format_timestamp(currentTime);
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

  set_segment_in(segment_in: number) {
    this._selected_segment.setAttribute("in", String(segment_in));
    this.#update_in_out_stamp();
  }

  set_segment_out(segment_out: number) {
    this._selected_segment.setAttribute("out", String(segment_out));
    this.#update_in_out_stamp();
  }

  get segment_duration() {
    const segment_pos =
      this._selected_segment.segment_out - this._selected_segment.segment_in;
    const seconds = segment_pos * this._duration;
    return seconds;
  }

  #update_in_out_stamp() {
    this.timestamp_in.textContent = format_timestamp(
      this._selected_segment.segment_in * this._duration,
    );
    this.timestamp_out.textContent = format_timestamp(
      this._selected_segment.segment_out * this._duration,
    );

    this.dispatchEvent(
      new PerformanceEditorTimelineSegmentDurationUpdateEvent(
        this.segment_duration,
      ),
    );
  }
}
