import html from "../html/perf-editor-timeline.html?raw";
import { PerformanceEditorElement } from "./perf-editor-element";

declare global {
  interface HTMLElementEventMap {
    "performance-editor-timeline-seek": PerformanceEditorTimelineSeekEvent;
  }
}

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

  constructor() {
    super(html);

    this.timeline = this.shadow.querySelector<HTMLElement>("#timeline-bar")!;
    this.playhead =
      this.shadow.querySelector<HTMLElement>("#timeline-playhead")!;

    const rect = this.timeline.getBoundingClientRect();
    const playhead_center = this.playhead.getBoundingClientRect().width / 2;

    this.timeline.addEventListener("click", (e) => {
      // get x pos of the click and move playhead
      const pos = (e.pageX - rect.left) / this.timeline.offsetWidth;
      this.playhead.style.left = `${e.pageX + playhead_center}px`;
      this.dispatchEvent(new PerformanceEditorTimelineSeekEvent(pos));
    });
  }
}
