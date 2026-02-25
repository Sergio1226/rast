# rast 🦀
An elegant and fast Command Line Interface (CLI) tool written in Rust for generating random data, designed for precision and ease of use.

## ✨ Features
- **Integers:** Generate numbers within a specific range (`min-max`).
- **Decimals:** Generate floats between 0 and 1 with customizable precision.
- **Clipboard Support:** Automatically copy results to your clipboard using the `-c` or `--copy` flag.
- **Stylized Output:** Professional and colorful terminal output powered by `owo-colors`.
- **Robust:** Built-in error handling for non-finite inputs, inverted ranges, and invalid formats.

## 🚀 Installation

### Option A: Download the Executable 
You do not need to have Rust installed on your system.
1. Download the `rast.exe` file from the [Releases](your-github-link-here/releases) section.
2. Create a folder on your system (e.g., `C:\tools\`).
3. Move the `rast.exe` file into that folder.
4. Add that folder to your system **PATH**:
   - Press the **Start** key and search for "Environment Variables".
   - Click on "Edit the system environment variables".
   - Under the "Advanced" tab, click the **Environment Variables** button.
   - In "User variables", find **Path**, select it, and click **Edit**.
   - Click **New** and paste the path to your folder (e.g., `C:\tools\`).
   - Click OK on all windows and restart your terminal.

### Option B: Build from Source 
If you have Rust installed:
1. Clone this repository.
2. Run the following command in the root directory:
   ```bash
   cargo install --path .