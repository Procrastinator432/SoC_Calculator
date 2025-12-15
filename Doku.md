# Technical Documentation: SoC Base Stat Calculator
## Overview
The **SoC Base Stat Calculator** is a desktop application developed in **Rust** using the **eframe** framework (a wrapper for **egui**). It is designed specifically for the game *Sword of Convallaria* to help players reverse-engineer the "Base Stats" of their characters by comparing equipment values.

## Dependencies
The project relies on the following crates in `Cargo.toml`:

* **eframe:** GUI framework for desktop applications.
* **egui:** Immediate mode GUI library (rendering engine).
* **image:** Used to load and process the window icon (`.png`) at runtime.
* **winres** (Build Dependency): Used to embed the application icon (`.ico`) into the Windows executable `.exe`.

## Data Structures
### 1. Constants
* `PAIR_NAMES`: A static array (`[&str; 5]`) defining the attribute names (e.g., "P.ATK", "HP"). This serves as a lookup table for the row labels in the UI.

### 2. Struct: `NumberPair`
Represents the state of a single data row (Stat).

* **Fields:** Stores inputs (`input_number1`, `input_number2`, `input_percent`) as `String` to facilitate direct text manipulation in the GUI.
* **Trait Implementation:** Implements `Default`, initializing strings as empty and `input_percent` to "10" by default.

### 3. Struct: `CalculatorApp`
The main state of the application.

* `pairs`: A vector (`Vec<NumberPair>`) holding the state for all 5 rows.
* `show_help`: A `boolean` flag to toggle the visibility of the "How to use" pop-up window.

## Application Logic
### Calculation Formula
The calculation is performed dynamically every frame within the `update` loop, provided all fields in a row contain valid floating-point numbers (`f64`).

* **Absolute Difference:** The difference between Value 1 and Value 2 is always positive (`.abs()`).
* **Error Handling:** Division by zero (if Percentage = 0) is caught and displayed as "Err: 0%".

### State Management
* **Reset:** Clears all input vectors and restores default values.
* **Help Window:** Toggles the `show_help` state. When true, an `egui::Window` is rendered on top of the central panel.

## GUI Layout & Design
The user interface is defined in the `update` method:

1. **Scaling:** `ctx.set_pixels_per_point(2.0)` is used for HiDPI scaling (larger text/controls).
2. **Layout:**
   * Uses a **CentralPanel** with vertical and horizontal centering.
   * **Grid System:** Displays data in a 5-column `egui::Grid` (Stat Name, Value 1, Value 2, %, Result).
3. **Visuals:**
   * Striped rows for readability.
   * Valid results are highlighted in **Green** and **Bold**.
   * Input fields use specific widths for alignment.
4. **Icons:**
   * **Window Icon:** Loaded via the `image` crate in `main.rs` and passed to `eframe::NativeOptions`.

## Build System & Deployment

To build the final standalone executable:

```bash
cargo build --release

```

The output file will be located at `target/release/SoC Base Stat Calculator.exe`.