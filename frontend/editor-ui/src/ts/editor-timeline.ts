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
    //listeners for adding cards
    const controls = document.querySelector("editor-controls")!;
    controls.addEventListener("gisst-save-state", this.appendState);
    controls.addEventListener("gisst-finish-performance", this.appendReplay);
    controls.addEventListener("gisst-save-save", this.appendSave);
  }

  //should probably eventually take arguments with the state info
  private appendState = (_e: GisstEvents["gisst-save-state"]) => {
    const card = document.createElement("editor-state-card");

    //attach dummy data
    card.setAttribute("name", "New State");
    card.setAttribute("time", "Now");
    this.querySelector(".editor-timeline-row")!.append(card);
  };

  private appendReplay = (_e: GisstEvents["gisst-finish-performance"]) => {
    const card = document.createElement("editor-replay-card");

    //attach dummy data
    card.setAttribute("name", "New Replay");
    card.setAttribute("description", "description here");
    card.setAttribute("time", "Now");
    this.querySelector(".editor-timeline-row")!.append(card);
  };

  private appendSave = (_e: GisstEvents["gisst-save-save"]) => {
    const card = document.createElement("editor-save-card");

    //attach dummy data
    card.setAttribute("name", "New Save");
    card.setAttribute("description", "description here");
    card.setAttribute("time", "Now");
    this.querySelector(".editor-timeline-row")!.append(card);
  };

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
          card.hidden = false;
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
