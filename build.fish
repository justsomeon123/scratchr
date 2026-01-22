#!/usr/bin/env fish
cargo build --release --quiet
sudo -p "Enter superuser password to install app" cp ./target/release/scratchr /usr/bin/scratchr
echo "Installed scratchr in /usr/bin"
sudo cp ./scratchr.desktop.bk ~/.local/share/applications/scratchr.desktop
echo "Installed scratchr.desktop in ~/.local/share/applications/"
