import "gisst-style/base.css";
import "../css/gisst-Performance-editor.css";

// custom elements
import { PerformanceEditorPlayer } from "./perf-editor-player";
import { PerformanceEditorSegment } from "./perf-editor-segment";
import { PerformanceEditorTimeline } from "./perf-editor-timeline";
import { PerformanceEditorControls } from "./perf-editor-controls";
import { PerformanceEditorExportCard } from "./perf-editor-export-card";
import { PerformanceEditorSidebar } from "./perf-editor-sidebar";
import { PerformanceEditorLayout } from "./perf-editor-layout";

customElements.define("performance-editor-controls", PerformanceEditorControls);
customElements.define("performance-editor-segment", PerformanceEditorSegment);
customElements.define("performance-editor-player", PerformanceEditorPlayer);
customElements.define(
  "performance-editor-export-card",
  PerformanceEditorExportCard,
);
customElements.define("performance-editor-sidebar", PerformanceEditorSidebar);
customElements.define("performance-editor-timeline", PerformanceEditorTimeline);
customElements.define("performance-editor-layout", PerformanceEditorLayout);
