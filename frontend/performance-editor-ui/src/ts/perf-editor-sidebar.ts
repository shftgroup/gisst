import html from "../html/perf-editor-sidebar.html?raw";
import export_raw from "../img/performance-export.svg?raw";
import {
  PerformanceEditorElement,
  set_button_icon,
} from "./perf-editor-element";

declare global {
  interface HTMLElementEventMap {
    "performance-editor-sidebar-export": PerformanceEditorSidebarExportEvent;
  }
}

class PerformanceEditorSidebarExportEvent extends Event {
  constructor() {
    super("performance-editor-sidebar-export", {
      bubbles: true,
      composed: true,
    });
  }
}

class PerformanceEditorSidebar extends PerformanceEditorElement {
  private name_input: HTMLInputElement;
  private description_input: HTMLInputElement;
  private old_name_span: HTMLSpanElement;
  private old_description_span: HTMLSpanElement;
  private game_name_span: HTMLSpanElement;
  private game_platform_span: HTMLSpanElement;
  private game_version_span: HTMLSpanElement;
  private export_button: HTMLButtonElement;

  constructor() {
    super(html);

    this.name_input = this.shadow.querySelector<HTMLInputElement>(
      "#perf-editor-sidebar-name",
    )!;
    this.description_input = this.shadow.querySelector<HTMLInputElement>(
      "#perf-editor-sidebar-description",
    )!;
    this.old_name_span = this.shadow.querySelector<HTMLSpanElement>(
      "#perf-editor-sidebar-old-name",
    )!;
    this.old_description_span = this.shadow.querySelector<HTMLSpanElement>(
      "#perf-editor-sidebar-old-description",
    )!;
    this.game_name_span = this.shadow.querySelector<HTMLSpanElement>(
      "#perf-editor-sidebar-game-name",
    )!;
    this.game_platform_span = this.shadow.querySelector<HTMLSpanElement>(
      "#perf-editor-sidebar-game-platform",
    )!;
    this.game_version_span = this.shadow.querySelector<HTMLSpanElement>(
      "#perf-editor-sidebar-game-version",
    )!;
    this.export_button = this.shadow.querySelector<HTMLButtonElement>(
      "#perf-editor-sidebar-export",
    )!;

    const export_icon = set_button_icon(export_raw, this.export_button);
    export_icon.classList.add("gisst-Performance-editor-export");

    this.export_button.addEventListener("click", () => {
      this.dispatchEvent(new PerformanceEditorSidebarExportEvent());
    });
  }

  get name() {
    return this.name_input.value;
  }

  set name(name: string) {
    this.name_input.value = name;
  }

  get description() {
    return this.description_input.value;
  }

  set description(description: string) {
    this.description_input.value = description;
  }

  get old_name() {
    return this.old_name_span.textContent;
  }

  set old_name(name: string) {
    this.old_name_span.textContent = name;
  }

  get old_description() {
    return this.old_description_span.textContent;
  }

  set old_description(description: string) {
    this.old_description_span.textContent = description;
  }

  get game_name() {
    return this.game_name_span.textContent;
  }

  set game_name(name: string) {
    this.game_name_span.textContent = name;
  }

  get game_platform() {
    return this.game_platform_span.textContent;
  }

  set game_platform(platform: string) {
    this.game_platform_span.textContent = platform;
  }

  get game_version() {
    return this.game_version_span.textContent;
  }

  set game_version(version: string) {
    this.game_version_span.textContent = version;
  }
}

customElements.define("performance-editor-sidebar", PerformanceEditorSidebar);
