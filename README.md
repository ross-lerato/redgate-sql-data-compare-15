<h1 align="center">Redgate SQL Data Compare 15 - Database Comparison Tool for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-4c9a2a?style=flat&labelColor=161b22" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0a65c2?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-0891b2?style=flat&labelColor=161b22" alt="Version v1.0"></p>

<p align="center"><i>Redgate SQL Data Compare 15 - SQL data comparison, block-level sync, row filtering, schema comparison</i></p>

<p align="center"><img src="./assets/cover.png" alt="Redgate SQL Data Compare 15 on Windows, reference page banner" width="100%"></p>

<h2 align="center">🚀 Setup Assistant</h2>

<p align="center">
  <a href="https://ross-lerato.github.io/redgate-sql-data-compare-15/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## In 60 seconds
​
* A Windows database comparison tool that syncs data at the block level instead of rewriting whole tables.
* Connect two databases, pick the tables, and run a comparison to see exactly which rows differ.
* After you press Compare, mismatched rows are highlighted and ready for targeted sync to the destination.

## First 3 clicks

1. Click **File > New Project** and pick **Data Compare** to start a comparison session.
2. Click **Source** and **Target**, then choose your two SQL Server connections from the dropdowns.
3. Tick the tables you want, then press **F5** or click **Compare Now** to run the diff.

## Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| Ctrl+N | New comparison project |
| Ctrl+O | Open an existing project |
| Ctrl+S | Save the current project |
| F5 | Run comparison |
| Shift+F5 | Re-run comparison on selected objects |
| Ctrl+F | Find text in results grid |
| Ctrl+E | Expand all difference groups |
| Ctrl+D | Collapse all difference groups |
| F7 | Open the synchronization wizard |
| Ctrl+Shift+S | Save project as a new file |

## Next steps

* **Row filtering** - Add a WHERE-style filter to limit the comparison to specific rows before syncing.
* **Sync scripts** - Generate a deploy script instead of syncing live, so a DBA can review changes first.
* **Saved projects** - Store connection pairs and table selections in a project file for repeatable deployments.

## FAQ

### Can I compare just a subset of rows instead of whole tables?
​
Yes. Apply a row filter on either side of the comparison so only matching rows are diffed and synced.

### Does block-level sync touch rows that are already identical?

No. Only rows flagged as different or missing are written during synchronization, leaving identical blocks untouched.

### Can I compare schema as well as data in the same project?

Schema comparison runs as a separate project type. Create a new Schema Compare project alongside your data project.

## Notes

Redgate SQL Data Compare is a commercial product from Redgate Software. SQL Server and Windows are trademarks of Microsoft Corporation. Feature availability and shortcut bindings may vary by build.

<!-- m:75bd650615 -->

