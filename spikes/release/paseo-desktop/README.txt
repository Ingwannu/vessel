Vessel GPUI desktop for Vessel 1

Open Vessel GPUI. It first tries the Vessel 1 daemon at 127.0.0.1:7767.
On a fresh machine, install the matching Vessel 1 desktop package for
your OS, which supplies the separate daemon and CLI. If the daemon is
stopped, use Start Vessel 1 daemon in Vessel GPUI. With a custom Vessel 1
installation, start it from its own app and then connect from GPUI.
Closing GPUI leaves the daemon running for other clients.

Linux (Ubuntu 24.04 amd64): install the .deb with apt, then open Vessel GPUI
from your desktop menu or run vessel-gpui. APT installs a system sans font
if needed for GPUI startup. A graphical session and a working Vulkan driver
are required. Mesa's Vulkan driver can be used.

Windows (x64): run the setup to install for your user. Open Vessel GPUI
from the Start menu. You can also extract the ZIP and open vessel-gpui.exe.
To remove a setup installation, use Installed apps.

macOS (Apple Silicon package): extract the ZIP and move Vessel GPUI.app to
Applications. Open it from Finder. The private build is ad-hoc signed and
macOS may restrict a quarantined copy.

Install a later GPUI build manually. License terms and font/GPUI notices
are included in the package.
