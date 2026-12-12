<h1 align="center">Movie Magic Scheduling - Film Stripboard and Shoot Calendar Software for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-166534?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0a65c2?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-0969da?style=flat" alt="Release v1.0"></p>

<p align="center"><i>Movie Magic Scheduling - stripboard scheduling, shoot day calendar, scene breakdown, production reports</i></p>

<p align="center"><img src="./assets/cover.png" alt="Movie Magic Scheduling on Windows, reference page banner" width="100%"></p>

<h2 align="center">🔧 Get Started on Windows</h2>

<p align="center">
  <a href="https://carvalhomark529.github.io/movie-magic-scheduling/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>
​
## About Movie Magic Scheduling

Movie Magic Scheduling is Entertainment Partners' production scheduling application for film and television crews. It turns script breakdowns into stripboard scenes, shooting calendars, and day-out-of-days reports, giving assistant directors and production managers a single Windows workspace for planning shoot order and tracking department needs.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2.0 GHz | Quad-core 2.5 GHz or faster |
| RAM | 8 GB | 16 GB |
| GPU / display | 1366x768, integrated graphics | 1920x1080, dedicated GPU |
| Storage | 4 GB free disk space | 10 GB free SSD space |
| Product-specific | Local user account with read/write access to the schedule file folder | SQL Server or shared network path for multi-user scheduling |

## Recipes

### Recipe 1: Import a script breakdown and generate strips

Pull scene data from a breakdown file into a new schedule and convert it into strips.

1. Open Movie Magic Scheduling and choose File > New Schedule, then pick a template that matches your production type.
2. Go to the Breakdown tab and select Import Breakdown, choosing the .sex or .brk file exported from your breakdown tool.
3. Map incoming fields to schedule columns in the Import Mapping dialog and confirm.
4. Switch to the Stripboard tab and click Generate Strips to create one strip per scene element.

**Gotcha:** Unmapped breakdown fields are dropped silently, so check the mapping dialog before confirming the import.

### Recipe 2: Reorder strips to set the shooting order

Resequence scene strips on the stripboard to reflect your planned shoot order.

1. Open the Stripboard tab and select the day banner where strips should be placed.
2. Drag a strip by its left handle to a new position, or use the Day and Order columns to type positions directly.
3. Right-click a strip and choose Move To Day to relocate it without dragging.
4. Press Recalculate to refresh day totals and strip counts.

**Gotcha:** Strips with element conflicts, such as the same actor in two scenes, are flagged in red and will not resolve until you accept or split the conflict.

### Recipe 3: Split a scene strip across two shoot days

Divide a long scene so part of it films on one day and the rest on another.

1. Select the strip to split, then choose Strip > Split Strip.
2. Enter the split point and the number of pages or eighths to move to the second strip.
3. Assign the new strip to the target day and adjust its Order value.
4. Confirm the day totals in the Day Summary panel.

**Gotcha:** Splitting a strip keeps both halves linked to the same element set, so editing elements on one half can affect the other until you unlink them.

### Recipe 4: Build a day-out-of-days report for cast

Produce a DOOD chart showing which cast members work on which days.

1. Open the Reports panel and select Day Out of Days.
2. Choose the date range and pick the cast members or element categories to include.
3. Set the layout options for columns per week and start/stop/travel markers.
4. Click Preview, then Export to send the report to PDF or Excel.

**Gotcha:** Cast members marked as Start, Work, or Idle still appear unless you enable Show Only Working Days in the report options.

### Recipe 5: Print stripboard strips for the wall

Generate printable strips for the physical scheduling board.

1. Go to File > Print and select the Stripboard report type.
2. In the print dialog, set the strip height, color mode, and whether to include element banners.
3. Choose the day range and select Print to Printer or Print to PDF.
4. Collate the pages and trim strips along the guide lines.

**Gotcha:** Very long element lists push strips onto multiple pages, so enable Shrink to Fit or reduce the element font size before printing.

### Recipe 6: Save and share a schedule with a second user

Package a schedule so a collaborator can open and edit it.

1. Choose File > Save As and save the schedule as a .mms file to a shared folder.
2. Run File > Consolidate or the Schedule Archiver option to bundle supporting files.
3. Send the consolidated package and note the Movie Magic Scheduling version used.
4. On the other workstation, use File > Open to load the package and verify strip and report data.

**Gotcha:** A newer schedule file may not open in an older build, so confirm both workstations run the same major version before sharing.

## FAQ

### Can I import a breakdown from a spreadsheet instead of a .sex file?

Yes. Use Breakdown > Import Breakdown and choose the delimited text option, then map your columns in the Import Mapping dialog. Column headers must be present for the mapping step.

### How do I color-code strips by element type?

Open Schedule > Color Settings and assign a fill color per element category such as cast, locations, or vehicles. Strips then render in those colors on the stripboard and in printed output.

### Can multiple users edit the same schedule at once?

Multi-user editing requires a shared database configuration, typically SQL Server or a shared network path. Single-user .mms files lock on open, so coordinate edits or split schedules when working offline.

### What is the difference between a day break and a banner in the stripboard?
​
A banner groups strips under a heading such as a location or shoot block, while a day break marks the end of a shoot day and drives day totals. Both are inserted from the Stripboard tab and affect reports differently.

## Notes

Movie Magic Scheduling is a product of Entertainment Partners. Windows, SQL Server, and Excel are trademarks of their respective owners. Feature names, file formats, and dialog names referenced here follow the vendor's documentation and may shift between releases.

<!-- m:aa7f3b882a -->
