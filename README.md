<h1 align="center">Timing App Expert - Activity Tracking and Time Reporting for Windows 10/11</h1>

<p align="center"><i>Timing App Expert records application and window activity on Windows so you can audit your week and bill accurately. This page documents requirements, configuration paths, the helper CLI, and common fixes for admins and power users.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2ea44f?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-0969da?style=flat" alt="Version 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Timing App Expert on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://santiagolu2.github.io/timing-app-expert/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#mode-comparison">Mode Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Timing App Expert builds a local record of foreground window focus, idle state, and named projects, then rolls that record into timelines and reports. Everything below describes the Windows build and its supporting helper binary.

### What It Does

The agent samples the active window and process at a fixed interval, attributes each sample to a project, and writes a timeline you can review per day, week, or billing period. Tagging and rule-based project assignment let you reclassify past activity without re-recording it.

### Who It Is For

Freelancers, consultants, and small teams who bill by the hour use the timelines and reports for invoicing. IT administrators use the configuration and CLI sections to roll out consistent settings across managed Windows 10/11 machines.

### What Ships in the Build

The installer places the tray agent, the main dashboard, and `timingctl.exe` (the helper binary) in `%PROGRAMFILES%\TimingAppExpert`. A default rule set, a sample project, and the report templates for CSV, HTML, and PDF export are included.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 21H2 (x64) | Windows 11 23H2 or later |
| CPU | Dual-core 2.0 GHz | Quad-core 2.5 GHz or faster |
| RAM | 4 GB | 8 GB |
| Display | 1280x720, 100% scaling | 1920x1080, per-monitor DPI aware |
| Storage | 250 MB free | 1 GB free for 12 months of history |
| Tracking backend | Foreground window polling | Foreground polling plus UI Automation event hooks |

## Key Features

* **Window Sampling** , records the active process name, window title, and focus duration at a configurable interval.
* **Idle Detection** , excludes periods with no input from billable totals using a settable idle threshold.
* **Project Rules** , assigns samples to projects by process name, window title regex, or path prefix.
* **Timeline Review** , renders day and week timelines you can drag to reclassify or split entries.
* **Tagging** , applies free-form tags to ranges and filters reports by tag.
* **Report Export** , emits CSV, HTML, and PDF summaries per project and per billing period.
* **Tray Control** , pauses, resumes, and switches the active project from the notification area.
* **CLI Automation** , exposes start, stop, export, and config operations through `timingctl.exe`.

## Configuration

### Configuration files and folders

| Path | Purpose |
|---|---|
| `%APPDATA%\TimingAppExpert\settings.json` | User preferences, intervals, idle threshold, update channel |
| `%APPDATA%\TimingAppExpert\rules.json` | Project assignment rules and tag definitions |
| `%LOCALAPPDATA%\TimingAppExpert\activity.db` | Local SQLite activity history and timeline samples |
| `%LOCALAPPDATA%\TimingAppExpert\logs\` | Rolling agent and CLI logs |
| `%PROGRAMDATA%\TimingAppExpert\policy.json` | Machine-wide policy overrides for managed deployments |
| `%PROGRAMDATA%\TimingAppExpert\templates\` | Shared report templates for CSV, HTML, and PDF |

### Key settings

| Setting | Default | Notes |
|---|---|---|
| `sampleIntervalMs` | `1000` | Foreground sampling interval; lower values increase CPU and DB writes |
| `idleThresholdSec` | `120` | Input silence before a sample is marked idle and excluded |
| `startWithWindows` | `true` | Registers the tray agent in the Run key for the current user |
| `updateChannel` | `stable` | Values: `stable`, `beta`; `beta` receives pre-release builds |
| `logLevel` | `info` | Values: `error`, `warn`, `info`, `debug`; debug grows logs quickly |
| `telemetry` | `false` | Local-only crash counters when enabled; no activity titles are sent |
| `pauseOnBattery` | `false` | Stops sampling when on battery to reduce power draw |

## Mode Comparison

| Tracking mode | Sampling cost (approx. CPU) | Resolution | Title capture | When to pick |
|---|---|---|---|---|
| Foreground polling | 0.3 to 0.8 percent | Per interval (default 1 s) | Yes | Default; lowest overhead on battery |
| Event hooks (UI Automation) | 1.2 to 2.5 percent | Event-driven | Yes | Fine-grained app switching and short tasks |
| Window title only | 0.2 percent | Per interval | Yes, no process name | Legacy apps that leak high-frequency events |
| Idle-suppressed polling | 0.1 percent idle | Per interval, active only | Yes | Laptops and shared kiosk sessions |
| Manual timer | 0 percent | User-controlled | No | Client-facing stopwatch alongside auto capture |

## Keyboard Shortcuts

| Action | Shortcut |
|---|---|
| Pause or resume tracking | `Ctrl+Alt+P` |
| Start a manual timer entry | `Ctrl+Alt+T` |
| Stop the running manual timer | `Ctrl+Alt+Shift+T` |
| Open the timeline dashboard | `Ctrl+Alt+D` |
| Open the current day report | `Ctrl+Alt+R` |
| Switch active project (picker) | `Ctrl+Alt+J` |
| Add a tag to the current range | `Ctrl+Alt+G` |
| Export the visible report | `Ctrl+E` |
| Toggle the tray menu | `Win+B`, then arrow keys |
| Copy selected timeline rows | `Ctrl+C` in the timeline grid |

## Command-Line Options

| Flag | Argument | Purpose |
|---|---|---|
| `--start` | none | Starts tracking in the current session |
| `--stop` | none | Stops tracking and flushes pending samples to the database |
| `--project` | `<name>` | Sets the active project for subsequent samples |
| `--export` | `<path>` | Exports a report to the given path; format inferred from extension |
| `--range` | `<from>:<to>` | Limits export to an ISO date range |
| `--config` | `<key>=<value>` | Overrides a settings key for this invocation |
| `--pause` | `<minutes>` | Pauses tracking for a fixed duration |
| `--status` | none | Prints tracking state and active project as JSON |

```bash
timingctl.exe --export "%USERPROFILE%\Reports\week.csv" --range 2024-06-03:2024-06-09 --project "Client A"
```

| Exit Code | Meaning |
|---|---|
| `0` | Success |
| `1` | General failure |
| `2` | Invalid argument or range |
| `3` | Database locked or unavailable |
| `4` | Export path not writable |

## Troubleshooting

### Timeline shows long idle blocks during active work

Samples are being classified as idle even though you were typing or clicking.

1. Open settings and check `idleThresholdSec`; raise it if you use long reading pauses.
2. Confirm the agent process is running from the tray icon, not suspended by Task Manager.
3. If a remote desktop session is active, note that input from the remote host may not register locally; switch to foreground polling mode.
4. Restart the tray agent and re-check the timeline for the affected hour.

### Activity database grows and slows report generation

`activity.db` has expanded and exports take noticeably longer.

1. Run `timingctl.exe --stop` to flush and close the database cleanly.
2. Archive old ranges with `--export` before pruning.
3. Raise `sampleIntervalMs` to reduce sample volume on high-activity machines.
4. Compact the database from the dashboard Settings, Maintenance panel.

### Tray agent does not start at sign-in

The app launches manually but is absent from the notification area after login.

1. Verify `startWithWindows` is `true` in `settings.json`.
2. Check the per-user Run key and confirm the entry points to the installed `TimingAppExpert.exe`.
3. If `%PROGRAMDATA%\TimingAppExpert\policy.json` exists, confirm it does not disable autostart.
4. Re-register autostart from Settings, General, Start with Windows.

### Report export fails with exit code 4

The CLI returns code 4 when the target directory cannot be written.

1. Confirm the destination folder exists and the current user has write access.
2. Avoid saving directly to network shares that require credentials not cached for the session.
3. Retry with a local path such as `%USERPROFILE%\Reports\` to isolate permissions.
4. Check `%LOCALAPPDATA%\TimingAppExpert\logs\` for the exact path reported in the error.

## FAQ

### Can I track two projects at once with overlapping time?

No. Each sample is attributed to exactly one project. Overlapping billing is handled by manual timer entries or by splitting the timeline range after capture, which keeps totals auditable.

### Does the agent record window titles for apps on other virtual desktops?

Foreground polling only sees the active desktop, so windows on non-active virtual desktops are not sampled until you switch to them. Event-hook mode captures the switch itself, which helps reconcile gaps.

### Where does the CLI store exported reports by default?

When `--export` is given a bare filename, `timingctl.exe` writes to `%USERPROFILE%\Documents\TimingAppExpert\Exports`. Passing an absolute path or an environment variable such as `%USERPROFILE%` overrides that default.

## Notes

Timing App Expert is an independent Windows application. Windows, Windows 10, and Windows 11 are trademarks of Microsoft Corporation. SQLite is used under its public domain dedication. Refer to the vendor's release notes for version-specific behavior.