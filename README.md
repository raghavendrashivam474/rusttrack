# 🦀 RustTrack

> A lightweight, native desktop workspace companion built with Rust and egui to track your learning milestones, daily tasks, and progress.

---

## ⚡ Tech Stack & Architecture

- **Language**: Rust (Edition 2024)
- **GUI Framework**: [`eframe 0.38.0`](https://github.com/emilk/egui/tree/master/crates/eframe) / [`egui 0.38.0`](https://github.com/emilk/egui)
- **Renderer**: Hardware-accelerated OpenGL / Glow
- **Serialization**: `serde` + `serde_json`
- **Data Storage**: Local JSON via standard platform directories (`directories-rs`)

---

## 🗺️ Sprint Roadmap

| Sprint | Milestone | Status | Description |
| :--- | :--- | :---: | :--- |
| **S0** | Project Bootstrap | ✅ Complete | Cargo initialization, dependencies, Git baseline |
| **S1** | First Light | ✅ Complete | Native desktop shell, viewport config, clean welcome interface |
| **S2** | Dashboard | ⏳ Next | Metrics overview, summary cards, workspace status |
| **S3** | Task Management | ⏳ Planned | Task creation, editing, status toggle, deletion |
| **S4** | Learning Checklist | ⏳ Planned | Topic checklists, progress tracking, milestones |
| **S5** | JSON Persistence | ⏳ Planned | Atomic local file storage, state load/save |
| **S6** | Finalization | ⏳ Planned | Polish, dark/light themes, release build |

---

## 🚀 Getting Started

### Prerequisites

- [Rust toolchain](https://www.rust-lang.org/tools/install) (1.85+ recommended for 2024 edition)
- Cargo package manager
- Windows x86_64 / Linux / macOS with OpenGL support

### Run Locally

```bash
# Clone the repository
git clone [https://github.com/raghavendrashivam474/rusttrack.git](https://github.com/raghavendrashivam474/rusttrack.git)
cd rusttrack

# Run the native desktop application
cargo run

```

### Build for Release

```bash
cargo build --release

```

The compiled binary will be available at `./target/release/rusttrack.exe` (or `./target/release/rusttrack` on Linux/macOS).

---

## 📐 Project Structure

```text
RustTrack/
├── docs/
│   ├── ARCHITECTURE.md          # Architectural decisions & GUI lifecycle
│   └── sprints/
│       └── S1-REPORT.md         # S1 completion & verification report
├── src/
│   └── main.rs                  # Native entry point and desktop UI shell
├── .gitignore
├── Cargo.lock
├── Cargo.toml
└── README.md

```

---

## 📄 License

This project is licensed under the MIT License.

```