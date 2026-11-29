import html from "../html/perf-editor-segment.html?raw";
import { PerformanceEditorElement } from "./perf-editor-element";

export class PerformanceEditorSegment extends PerformanceEditorElement {
  static observedAttributes = ["in", "out"];
  private segment: HTMLDivElement;

  constructor() {
    super(html);
    this.segment = this.shadow.querySelector<HTMLDivElement>(
      ".gisst-Performance-editor-timeline-segment",
    )!;
    this.update();
  }

  attributeChangedCallback(
    name: string,
    _old_value: number,
    new_value: number,
  ) {
    if (name === "in" && new_value > this.segment_out) {
      this.setAttribute("out", "1");
      return;
    }
    if (name === "out" && new_value < this.segment_in) {
      this.setAttribute("in", "0");
      return;
    }

    this.update();
  }

  update() {
    this.segment.style.width = `${(this.segment_out - this.segment_in) * 100}%`;
    this.segment.style.left = `${this.segment_in * 100}%`;
  }

  get segment_in() {
    return this.#get_attribute("in", 0);
  }

  get segment_out() {
    return this.#get_attribute("out", 1);
  }

  #get_attribute(name: string, fallback: number): number {
    const attrib_str = this.getAttribute(name);
    const attrib = attrib_str ? Number(attrib_str) : fallback;
    return attrib !== null && !Number.isNaN(attrib) ? attrib : fallback;
  }
}
