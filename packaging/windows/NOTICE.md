Third-party notices for the Windows distribution
================================================

UnbloatedTube itself is licensed under the GNU Affero General Public License v3; see `LICENSE`.

The installer also carries these programs in `runtime\`. They are separate executables, started by
the app, and keep their own licenses:

| Program | Version in this build | License | Source / notice |
| --- | --- | --- | --- |
| mpv | 20261111 (`bcde6b93cc`) | GPL v2 or later | https://github.com/shinchiro/mpv-winbuild-cmake and https://github.com/mpv-player/mpv |
| FFmpeg | git `cd4e96eb3` | GPL/LGPL depending on components | https://github.com/shinchiro/mpv-winbuild-cmake |
| yt-dlp | 2026.11.23 | GPL v3 or later for the bundled executable | https://github.com/yt-dlp/yt-dlp |
| deno | v2.9.8 | MIT | https://github.com/denoland/deno |

Full license texts either came from the upstream builds (`mpv-*`, `ffmpeg-*`, `mpv-*`) or are
copied next to this file (`yt-dlp-*`, `mpv-COPYRIGHT`, `mpv-LICENSE.GPL`, `mpv-LICENSE.LGPL`).
`yt-dlp-THIRD_PARTY_LICENSES.txt` lists the licenses of everything inside `yt-dlp.exe`.

For the corresponding source of any GPL program in this distribution, use the exact Git commits
linked above. Copies of the upstream source are also available from the release pages of the
respective projects.

yt-dlp is copied into the user's data folder on first run and updates itself there, so it does not
need write access to the installation directory. Removing the app does not remove that copy.
