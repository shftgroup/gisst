import html from "../html/editor-timeline.html?raw";
import { GisstElement } from "./globals";

class EditorTimeline extends GisstElement {
  private filterValue = "";
  private selectedValue = "";

  connectedCallback() {
    if (this.querySelector(".editor-timeline-row")) {
      return;
    }

    const template = document.createElement("template");
    template.innerHTML = html;
    this.append(template.content.cloneNode(true));

    const empty = this.querySelector(".editor-timeline-empty");
    const card = this.querySelector(
      "editor-state-card, editor-save-card, editor-replay-card",
    );
    if (empty && card) {
      empty.remove();
    }

    //listen for tab event and call handleTabChange
    const layout = this.closest("editor-layout");
    layout?.addEventListener("gisst-tab", this.handleTabChange);
  }

  get filter() {
    return this.filterValue;
  }

  set filter(value: string) {
    this.filterValue = value;
  }

  get selected() {
    return this.selectedValue;
  }

  set selected(value: string) {
    this.selectedValue = value;
  }

  private handleTabChange = (event: GisstEvents["gisst-tab"]) => {
    //console.log("in here");
    //get the current tab from the event
    const tabId = event.detail.tabId;
    //set the filter to the current tabID
    this.filter = tabId;
    //find the cards that exist
    const cards = this.querySelectorAll<HTMLElement>(
      "editor-state-card, editor-replay-card, editor-save-card",
    );
    //filter the cards based on the selected tab
    cards.forEach((card) => {
      switch (this.filter) {
        case "all":
          card.hidden = card.matches("editor-save-card");
          break;
        case "performances":
          card.hidden = !card.matches("editor-replay-card");
          break;
        case "states":
          card.hidden = !card.matches("editor-state-card");
          break;
        case "saves":
          card.hidden = !card.matches("editor-save-card");
          break;
        case "log":
          break; //need to change to handle action log, will be implemented in UI-7
        case "info":
          break; //need to change to handle info, will be implemented in UI-6
        default:
          card.hidden = false;
      }
    });
  };
}
customElements.define("editor-timeline", EditorTimeline);
