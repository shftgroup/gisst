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
  private _segments: PerformanceEditorSegment[];
  private _selected_segment: PerformanceEditorSegment;
  private _playback_timestamp: HTMLElement;
  private _video_duration_timestamp: HTMLElement;
  private timestamp_in: HTMLElement;
  private timestamp_out: HTMLElement;
  private _segment_duration_timestamp: HTMLElement;
  private _video_duration: number = 0;

  constructor() {
    super(html);

    this.timeline = this.shadow.querySelector<HTMLElement>("#timeline-track")!;
    this.playhead =
      this.shadow.querySelector<HTMLElement>("#timeline-playhead")!;

    // TODO: Remove hardcoded segment
    this._selected_segment = new PerformanceEditorSegment();
    this._segments = [this._selected_segment];
    this.timeline.appendChild(this._selected_segment);

    this._playback_timestamp = this.shadow.querySelector<HTMLElement>(
      "#timeline-playback-timestamp",
    )!;
    this._video_duration_timestamp = this.shadow.querySelector<HTMLElement>(
      "#timeline-video-duration",
    )!;
    this.timestamp_in = this.shadow.querySelector<HTMLElement>(
      "#timeline-timestamp-in",
    )!;
    this.timestamp_out = this.shadow.querySelector<HTMLElement>(
      "#timeline-timestamp-out",
    )!;
    this._segment_duration_timestamp = this.shadow.querySelector<HTMLElement>(
      "#timeline-segment-duration",
    )!;
  }

  connectedCallback() {
    // handle playhead dragging -- mouse pointer events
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

  move_playhead(e: PointerEvent) {
    const rect = this.timeline.getBoundingClientRect();
    this.playhead_pos =
      (e.clientX - rect.left - this.timeline.clientLeft) /
      this.timeline.clientWidth;
    this.dispatchEvent(
      new PerformanceEditorTimelineSeekEvent(this.playhead_pos),
    );
  }

  set video_duration(duration: number) {
    this._video_duration = duration;
    const timestamp = format_timestamp(duration);
    this._video_duration_timestamp.textContent = timestamp;
    this.timestamp_out.textContent = timestamp; // default mark out is at the end
  }

  set playback_timestamp(currentTime: number) {
    this._playback_timestamp.textContent = format_timestamp(currentTime); // current time of playhead
  }

  get segment_duration() {
    // segment duration in seconds = (out - in) * total video length
    const segment_pos =
      this._selected_segment.segment_out - this._selected_segment.segment_in;
    const seconds = segment_pos * this._video_duration;
    return seconds;
  }

  get playhead_pos(): number {
    return this._playhead_pos;
  }

  set playhead_pos(playhead_pos: number) {
    const pos = Math.min(1, Math.max(0, playhead_pos));
    this._playhead_pos = pos;
    this.playhead.style.left = `${pos * 100}%`;
  }

  get segments(): PerformanceEditorSegment[] {
    return this._segments;
  }

  set_segment_in(segment_in: number) {
    this._selected_segment.setAttribute("in", String(segment_in));
    this.#update_timestamps();
  }

  set_segment_out(segment_out: number) {
    this._selected_segment.setAttribute("out", String(segment_out));
    this.#update_timestamps();
  }

  #update_timestamps() {
    // update the in, out, and segment duration timestamps
    this.timestamp_in.textContent = format_timestamp(
      this._selected_segment.segment_in * this._video_duration,
    );
    this.timestamp_out.textContent = format_timestamp(
      this._selected_segment.segment_out * this._video_duration,
    );
    this._segment_duration_timestamp.textContent = format_timestamp(
      this.segment_duration,
    );
    this.dispatchEvent(
      new PerformanceEditorTimelineSegmentDurationUpdateEvent(
        this.segment_duration,
      ),
    );
  }
}
