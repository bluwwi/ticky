import { version } from "../package.json";

const releases = "https://github.com/bluwwi/ticky/releases";
export const releaseTag = `v${version.replace(/\.0$/, "")}`;
export const releaseUrl = `${releases}/tag/${releaseTag}`;
export const installerUrl = `${releases}/download/${releaseTag}/Ticky-${version}-windows-x64-setup.exe`;
