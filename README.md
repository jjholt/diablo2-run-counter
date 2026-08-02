# Diablo 2 Run Counter
TUI to help you keep track of your runs in diablo 2

<img width="640" height="705" alt="image" src="https://github.com/user-attachments/assets/7f2b1f68-ba66-4df1-b68f-5f92f905d83a" />

Prints your runs to file if you want to analyse the data later
## Getting started

Download the repo and run it with
```bash
cargo run --release
```

### Settings
<img width="640" height="705" alt="image" src="https://github.com/user-attachments/assets/95cef533-375c-43f2-8be5-d0b07e8ee8b4" />

The settings page works with vim motions. `O`/`i` and `o`/`a` to insert a line above or below, respectively.

`h`/`l` navigate between headers. `tab` jumps to save/cancel. `j`/`k` move up/down.

Settings are populated into `~/.config/diablo2_runs`
### Optional
We use evdev to monitor key presses, which means the program must run as a super user. You can create a udev rule:

Add yourself to the input group (read keyboard)
`sudo usermod -aG input $USER`

Allow writing to uinput without root — create a udev rule:
```bash
echo 'KERNEL=="uinput", GROUP="input", MODE="0660"' \
  | sudo tee /etc/udev/rules.d/99-uinput.rules
sudo udevadm control --reload-rules && sudo udevadm trigger
```
