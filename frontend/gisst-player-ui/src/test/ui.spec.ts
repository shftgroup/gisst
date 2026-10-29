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
   //look at where the saves are on the screen
   await page.locator('#gisst-states-tab').click(); 
   //get the list
   const gisstStatesList = page.locator("#gisst-states-list");
   //get state card-title
   const latestState = gisstStatesList.locator("div.card-list-object").first();
   //set up new name
   const newName = "the name has been changed!";
   //click edit button
   await latestState.locator("button.edit-button").click();
   // find input box
   const stateNameInput = latestState.locator('input[name$="_state_name"]');
   await expect(stateNameInput).toBeVisible();
   // change the name
   await stateNameInput.fill(newName);
   // hit a button so it knows something changes
   await stateNameInput.press("Tab");
   // click
   await latestState.locator("button.edit-button").click();
   // did it change
   await expect(latestState.locator("h5.card-title")).toHaveText(newName);
 });


 /*test("Test Edit Textbox Blank", async ({page}) => {
   await page.goto("/");
   //make a state to edit things on
   await page.getByRole("button", { name: "Save State" }).click();
   //look at where the saves are on the screen
   await page.locator('#gisst-states-tab').click(); 
   //get the list
   const gisstStatesList = page.locator("#gisst-states-list");
   //get state card-title
   const latestState = gisstStatesList.locator("div.card-list-object").first();
   const title = latestState.locator("h5.card-title");

   const oldName = (await title.textContent()) || "";
   const newName = " ";
   await latestState.locator("button.edit-button").click();
  
   // find input box
   const stateNameInput = latestState.locator('input[name$="_state_name"]');
   await expect(stateNameInput).toBeVisible();
    // change the name
    await stateNameInput.fill(newName);

    // hit a button so it knows something changes
    await stateNameInput.press("Tab");

    // click
    await latestState.locator("button.edit-button").click();

    // did it change
    await expect(latestState.locator("h5.card-title")).toHaveText(oldName);
 });*/
  