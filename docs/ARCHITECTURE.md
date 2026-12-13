# RustTrack Architecture & Technical Overview

## 1. Architectural Philosophy

RustTrack follows a minimal, robust, immediate-mode desktop design. The guiding principle is:

> **First, make it run. Then make it useful.**

Features are introduced sprint-by-sprint with zero speculative abstractions.

---

## 2. Component Responsibilities (S1 Foundation)

```text
                       ┌────────────────────────────┐
                       │          main()            │
                       │ (NativeOptions & Viewport) │
                       └─────────────┬──────────────┘
                                     │
                                     ▼
                       ┌────────────────────────────┐
                       │       RustTrackApp         │
                       │     (Runtime State)        │
                       └─────────────┬──────────────┘
                                     │
                                     ▼
                       ┌────────────────────────────┐
                       │   impl eframe::App for     │
                       │        RustTrackApp        │
                       │        (ui method)         │
                       └─────────────┬──────────────┘
                                     │
        ┌────────────────────────────┼────────────────────────────┐
        ▼                            ▼                            ▼
┌──────────────┐             ┌──────────────┐             ┌──────────────┐
│  Top Header  │             │ Hero Canvas  │             │ Bottom Status│
│ (Brand/Badge)│             │ (Pills/Info) │             │ (Renderer/OS)│
└──────────────┘             └──────────────┘             └──────────────┘

```

### Key Components

* **`main()`**: Initializes window properties (`egui::ViewportBuilder`) including title, default inner size (`1000×700`), minimum bounds (`750×520`), and launches `eframe::run_native`.
* **`RustTrackApp`**: Holds pure application runtime state. Implements `Default` for zero-boilerplate setup.
* **`eframe::App::ui`**: Immediate-mode UI loop driven on frame repaints, rendering container frames, cards, and metadata.

---

## 3. UI Container Strategy

* Native dark theme with balanced color palette:
* **Background**: `#101114`
* **Card Container**: `#181A20`
* **Accent**: `#F5874B` (Rust orange)


* Containers use `CornerRadius::same(u8)` and explicit `inner_margin` paddings to eliminate raw borders.
* Standard cross-platform typography without custom font glyph dependencies.

---

## 4. Evolution Roadmap

* **S2**: Introduce module separation (`src/ui/`, `src/state/`) as dashboard models are defined.
* **S5**: Integrate `serde` and `directories` with atomic write semantics (`.tmp` write $\rightarrow$ rename) for local JSON persistence.

```