/**
 * Versions shown on /download, newest first. Empty until v0.1 ships: add an entry per release with its
 * real notes and files (size and sha256 from the built artifact, never typed from memory).
 */
export interface ReleaseFile {
  platform: 'windows' | 'linux' | 'macos';
  /** What it is, e.g. "Installer (x64)". */
  label: string;
  url: string;
  bytes: number;
  sha256: string;
}
export interface Release {
  version: string;
  /** ISO date, e.g. "2026-12-01". */
  date: string;
  /** One line: what this release is about. */
  summary: string;
  notes: string[];
  files: ReleaseFile[];
}

export const RELEASES: Release[] = [
  {
    version: '0.1.1',
    date: '2026-12-30',
    summary: 'Dawnroom on the Mac: Apple silicon, through Metal.',
    notes: [
      'macOS on Apple silicon (M1 and newer), experimental: Studio, the CLI and the MCP server, running models on the Mac’s GPU through Metal. Needs macOS 26 or newer; Dawnroom checks and says so if yours is older.',
      'The engine asks Metal how much of the unified memory the GPU may use, and checks each model’s fit against that, not the whole number on the box.',
      'The install script works on a Mac too: it puts Studio in Applications in your home folder and dawnroom on your PATH.',
      'The Mac app isn’t notarized yet: the first time you open it from the .dmg, macOS asks you to allow it in System Settings, Privacy & Security. The install script avoids that.',
      'Linux: first run always offers the root drive, so containers and live USBs no longer show no drive to choose.',
      'dawnroom doctor and /api/hardware show the macOS or glibc version the runtime is checked against.',
    ],
    files: [
      { platform: 'macos', label: 'App (.dmg)', url: 'https://github.com/DawnlightLabs/dawnroom/releases/download/v0.1.1/Dawnroom_0.1.1_aarch64.dmg', bytes: 11522084, sha256: 'de69ff47a0a29bc86c94d221927f37becd048e5de426a336d47a638d5877566e' },
      { platform: 'macos', label: 'CLI and engine (tar.gz)', url: 'https://github.com/DawnlightLabs/dawnroom/releases/download/v0.1.1/dawnroom-0.1.1-macos-arm64.tar.gz', bytes: 6004632, sha256: 'ef8ced0d8993e83bce9a84d5f52c48381a10c42fc727c6e42ffe6af26c418254' },
      { platform: 'windows', label: 'Installer (x64)', url: 'https://github.com/DawnlightLabs/dawnroom/releases/download/v0.1.1/Dawnroom_0.1.1_x64-setup.exe', bytes: 7774700, sha256: '7a774008c387eb42e35c2b7751a268acd4b26b4464f0cfd57cf794456f4bb397' },
      { platform: 'windows', label: 'CLI and engine (zip)', url: 'https://github.com/DawnlightLabs/dawnroom/releases/download/v0.1.1/dawnroom-0.1.1-windows-x64.zip', bytes: 5732509, sha256: 'eb79e6e4207c0a41a7e73f0784d06a49540ffb5d08eb33c37bf18c3a0bc57bc2' },
      { platform: 'linux', label: 'AppImage (Studio + engine)', url: 'https://github.com/DawnlightLabs/dawnroom/releases/download/v0.1.1/Dawnroom_0.1.1_amd64.AppImage', bytes: 92916216, sha256: '9c1fd5630525d5f501452122b6c6b9370611a9aee47f47a3836e826ad9025eda' },
      { platform: 'linux', label: '.deb (Studio + engine)', url: 'https://github.com/DawnlightLabs/dawnroom/releases/download/v0.1.1/Dawnroom_0.1.1_amd64.deb', bytes: 13550460, sha256: 'c5da0a714be52426586b353c1828dbb9606339a4992a1043505aeaa4617d23cf' },
      { platform: 'linux', label: 'CLI and engine (tar.gz)', url: 'https://github.com/DawnlightLabs/dawnroom/releases/download/v0.1.1/dawnroom-0.1.1-linux-x64.tar.gz', bytes: 6629072, sha256: 'a75d8d73502781363c88bcd9e636b8fe304e5b5003f1215399873eb47d214504' },
    ],
  },
  {
    version: '0.1.0',
    date: '2026-11-20',
    summary: 'The first release: local image generation and editing, with Studio, a CLI and an MCP server.',
    notes: [
      'Generate and edit images with 34 open models; Auto picks the model for you.',
      'Custom models from Hugging Face or your disk, checked before anything is downloaded.',
      'Windows: NVIDIA through CUDA; AMD, Intel Arc and built-in graphics through Vulkan (experimental).',
      'Linux is experimental and needs glibc 2.43 or newer (Ubuntu 26.04, current Fedora or Arch).',
    ],
    files: [
      { platform: 'windows', label: 'Installer (x64)', url: 'https://github.com/DawnlightLabs/dawnroom/releases/download/v0.1.0/Dawnroom_0.1.0_x64-setup.exe', bytes: 7826573, sha256: '88556b89438a0129090db8ee31c826a0a51085aad080410d33960c0dd712cc96' },
      { platform: 'windows', label: 'CLI and engine (zip)', url: 'https://github.com/DawnlightLabs/dawnroom/releases/download/v0.1.0/dawnroom-0.1.0-windows-x64.zip', bytes: 5769237, sha256: 'aa6733180674b22d749f3d6a8830e3e2590146a6979f2dbce2765125d3f95d53' },
      { platform: 'linux', label: 'AppImage (Studio + engine)', url: 'https://github.com/DawnlightLabs/dawnroom/releases/download/v0.1.0/Dawnroom_0.1.0_amd64.AppImage', bytes: 92965368, sha256: 'fa3a1e5edaa0b01974316370c98c519c94cb19e87adb923379310c31a1410ec9' },
      { platform: 'linux', label: '.deb (Studio + engine)', url: 'https://github.com/DawnlightLabs/dawnroom/releases/download/v0.1.0/Dawnroom_0.1.0_amd64.deb', bytes: 13564176, sha256: '4373e90443721062abd1ff478355d46e863421f361a9b942ed8d7d60f0f68246' },
      { platform: 'linux', label: 'CLI and engine (tar.gz)', url: 'https://github.com/DawnlightLabs/dawnroom/releases/download/v0.1.0/dawnroom-0.1.0-linux-x64.tar.gz', bytes: 6623001, sha256: '3be634a58ad99f7210c261877f74101897a291cb15cfd895df5bbd3cbadb9340' },
    ],
  },
];
