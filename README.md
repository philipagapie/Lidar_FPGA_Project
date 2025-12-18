# LiDAR Ground Segmentation FPGA (RustHDL)

## Synopsis
This project implements a real-time ground segmentation method for LiDAR point clouds, targeted at FPGAs. It uses the Slope Thresholding algorithm to separate obstacles from the ground (drivable surface).

We wrote the hardware description in RustHDL. This is a type-safe language that compiles into Verilog, which helps avoid common logic errors.

## Project Structure
* `src/` - Contains the Rust source code (`main.rs`) for the pipeline.
* `verilog_output/` - The generated Verilog file (`ground_segmentation.v`) is saved here. It can be used directly in Vivado or Quartus.
* `simulation/` - Contains the waveform file (`lidar_waves.vcd`) and a screenshot of the results (`simulation_result.png`).

## Requirements
* Rust Toolchain (latest stable version)
* RustHDL library (v0.46.0)

## Build Instructions

### 1. Create Verilog
To generate the Verilog code from the Rust files, run:
```bash

cargo run
