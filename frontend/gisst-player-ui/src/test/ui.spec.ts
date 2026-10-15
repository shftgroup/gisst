import { test, expect } from "@playwright/test";

test("has title", async ({ page }) => {
  // basic test to start things off

  await page.goto("/");

  await expect(page).toHaveTitle("Vite + TS");
});

test("Recording Performances", async ({ page }) => {
  await page.goto("/");

  const gisstReplayList = page.locator("#gisst-replays-list");
  const initialCount = await gisstReplayList
    .locator("li.replay-list-item")
    .count();

  await page.getByRole("button", { name: "Start Performance" }).click();
  await page.getByRole("button", { name: "Finish Performance" }).click();

  // Expects recording replay to have added another replay to the list
  await expect(gisstReplayList.locator("li.replay-list-item")).toHaveCount(
    initialCount + 1,
  );
});

test("Save State button", async ({ page }) => {
  await page.goto("/");

  const gisstStatesList = page.locator("#gisst-states-list");
  const initialCount = await gisstStatesList.locator("div[id*=state]").count();

  await page.getByRole("button", { name: "Save State" }).click();

  // Expects the Save State button to have added another state to the list
  await expect(gisstStatesList.locator("div[id*=state]")).toHaveCount(
    initialCount + 1,
  );
});

test("Create Savefile button", async ({ page }) => {
  await page.goto("/");

  const gisstSaveList = page.locator("#gisst-saves");
  const initialCount = await gisstSaveList
    .locator("div.card-list-object")
    .count();

  await page.getByRole("button", { name: "Create Savefile" }).click();

  // Expects the Create Savefile button to have added another save to the list
  await expect(gisstSaveList.locator("div.card-list-object")).toHaveCount(
    initialCount + 1,
  );
});

test("Save State timestamp", async ({ page }) => {
  await page.goto("/");

  const gisstStatesList = page.locator("#gisst-states-list");

  const currentTimestampMil = Date.now();
  await page.getByRole("button", { name: "Save State" }).click();

  const latestState = gisstStatesList.locator("div[id*=state]").last();
  const stateCreatedString = await latestState.getByText("Created").innerText();
  const stateTimestamp = stateCreatedString.replace("Created", "").trim();
  const stateTimestampMil = stateTimestamp
    ? new Date(stateTimestamp).getTime()
    : 0;

  const timeDifference = Math.abs(currentTimestampMil - stateTimestampMil);
  expect(timeDifference).toBeLessThan(2000);
});

const zoomButtons = [
  { name: "0.5x", width: 240, height: 180 },
  { name: "1x", width: 480, height: 360 },
  { name: "2x", width: 960, height: 720 },
];

test.describe("Zoom Buttons", () => {
  for (const button of zoomButtons) {
    test(`${button.name} button`, async ({ page }) => {
      await page.goto("/");

      await page.getByRole("button", { name: button.name }).click();
      const emulatorDiv = page.locator("#canvas_div");

      await expect(emulatorDiv).toHaveCSS("width", `${button.width}px`);
      await expect(emulatorDiv).toHaveCSS("height", `${button.height}px`);
    });
  }
});

 test("Test Edit Textbox", async ({page}) => {
   await page.goto("/");
   //make a state to edit things on
   await page.getByRole("button", { name: "Save State" }).click();
   const gisstStatesList = page.locator("#gisst-states-list");
   //get state card-title
   const latestState = gisstStatesList.locator("div[id*=state]").last();
   const oldName = await latestState.locator(".card-title").innerText();
   //new name
   const newName = "changed-state-name";
   //click edit button
   await latestState.locator(".edit-button").click();
   //change text in the textbox
   const textbox = latestState.getByRole("textbox");
   await textbox.fill(newName);
   //another edit click to confirm change
   await latestState.locator(".edit-button").click();
   //check the name changed
   const updatedName = await latestState.locator(".card-title").innerText();


   expect(updatedName).toBe(newName);
   expect(updatedName).not.toBe(oldName);
 })

  test("Test Edit Textbox Blank", async ({page}) => {
   await page.goto("/");
   //make a state to edit things on
   await page.getByRole("button", { name: "Save State" }).click();
   const gisstStatesList = page.locator("#gisst-states-list");
   //get state card-title
   const latestState = gisstStatesList.locator("div[id*=state]").last();
   const oldName = await latestState.locator(".card-title").innerText();
   //new name
   const newName = "";
   //click edit button
   await latestState.locator(".edit-button").click();
   //change text in the textbox
   const textbox = latestState.getByRole("textbox");
   await textbox.fill(newName);
   //another edit click to confirm change
   await latestState.locator(".edit-button").click();
   //check the name changed
   const updatedName = await latestState.locator(".card-title").innerText();

   //name should NOT have changed because it is blank, should remain the original name
   expect(updatedName).toBe(oldName);
   expect(updatedName).not.toBe(newName);
 })