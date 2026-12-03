# Oyenza Studio

A personal, local-first macOS desktop **Island** application providing ambient media, productivity, and utility surfaces without paid tiers or cloud accounts.

## Core Surfaces

**Island (灵动岛)**:
The primary floating pill surface docked at the top of the macOS screen, expanding into interactive pages when hovered or clicked.
_Avoid_: Bar, notch widget, HUD

**Today (今日)**:
A local overview page on the **Island** displaying the current date, a five-week calendar grid, and local system status tiles.
_Avoid_: Agenda, calendar sync, dashboard

**Music (音乐)**:
The **Island** page controlling local media playback and displaying synchronized lyrics.
_Avoid_: Player, audio tab

**Focus (专注)**:
The **Island** timer page for timed work and break sessions.
_Avoid_: Pomodoro, timer tab

**Tasks (待办)**:
The **Island** checklist page for creating, completing, and managing personal to-do items.
_Avoid_: Todos, checklist, reminders

**Shelf (暂存架)**:
A temporary drag-and-drop holding tray on the **Island** for files and snippets.
_Avoid_: Drop zone, clipboard, tray

**Phone Drop (手机快传)**:
Local-network file transfer between a phone browser and the **Island** via a local HTTP endpoint.
_Avoid_: AirDrop, local drop

**Paired Drop (跨网快传)**:
Cross-network phone-to-desktop file transfer using a paired device secret relayed through the signaling server, without requiring an account.
_Avoid_: Cloud drop, account sync

**Notifications (通知)**:
The **Island** surface for viewing recent desktop alerts and reminders.
_Avoid_: Inbox, alerts tab

**Add-ons (扩展)**:
Optional, free modules that can be toggled on or off on the **Island** and downloaded on demand when they require external data.
_Avoid_: Plugins, extensions, Pro add-ons

**Settings (设置)**:
The **Island** quick-settings page and its companion advanced preferences window.
_Avoid_: Preferences, config

## Add-on Modules

**Prayer times (礼拜时间)**:
An **Add-ons** module displaying daily prayer schedules and reminders for a chosen city.
_Avoid_: Sholat

**Japanese readings (日语注音)**:
An **Add-ons** module adding romanized readings to Japanese lyrics on the **Music** page using a downloadable dictionary.
_Avoid_: Romaji, furigana

**Script reader (提词器)**:
An **Add-ons** module providing a scrolling teleprompter overlay on the **Island**.
_Avoid_: Teleprompter, prompter

**System (系统)**:
An **Add-ons** module showing live CPU, memory, disk, and power metrics.
_Avoid_: Activity monitor, stats

**Stocks (行情)**:
An **Add-ons** module tracking public market tickers without requiring an account.
_Avoid_: Finance, portfolio

**Caffeine (咖啡因)**:
An **Add-ons** module for logging and tracking daily caffeine intake, including custom drinks.
_Avoid_: Coffee tracker

**Screen recorder (录屏)**:
An **Add-ons** module for capturing macOS screen recordings directly from the **Island**.
_Avoid_: Capture, screencast

## Themes & Localization

**Theme (主题)**:
The visual appearance preset applied to the **Island**: **Classic (经典)**, **Oyen (Oyen)**, **Glass (玻璃)**, **Pill (胶囊)**, or **Diorama (像素微景)**.
_Avoid_: Skin, style

**Language Preference (语言偏好)**:
The user-selected UI language setting (`Auto`, `English`, or `简体中文`) that resolves to an active **Locale** on the **Island**, **Settings**, and macOS menu bar.
_Avoid_: Region, translation mode

**Locale (生效语言)**:
The resolved display language (`en` or `zh-CN`) currently used to render native UI text and date formats.
_Avoid_: Lang code

**Preedit (预编辑文本)**:
Uncommitted composition text produced by a macOS input method (IME) and rendered inline with an underline before the user commits characters into a text field such as **Tasks**.
_Avoid_: Marked text, raw input, draft text
