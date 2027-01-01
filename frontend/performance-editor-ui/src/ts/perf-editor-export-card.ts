import html from "../html/perf-editor-export-card.html?raw";
import { PerformanceEditorElement } from "./perf-editor-element";

export class PerformanceEditorExportCard extends PerformanceEditorElement {
  private progress_title: HTMLSpanElement;
  private progress_bar: HTMLProgressElement;
  private progress_text: HTMLSpanElement;

  constructor() {
    super(html);

    this.progress_title = this.shadow.querySelector(
      ".gisst-Performance-editor-sidebar-progress-title",
    )!;
    this.progress_bar = this.shadow.querySelector(
      ".gisst-Performance-editor-sidebar-progress-bar",
    )!;
    this.progress_text = this.shadow.querySelector(
      ".gisst-Performance-editor-sidebar-progress-text",
    )!;
  }

  get title() {
    return this.progress_title.textContent;
  }

  set title(title: string) {
    this.progress_title.textContent = title;
  }

  get progress() {
    return this.progress_bar.value;
  }

  set progress(progress: number) {
    this.progress_bar.value = progress;
  }

  get text() {
    return this.progress_text.textContent;
  }

  set text(text: string) {
    this.progress_text.textContent = text;
  }
}
