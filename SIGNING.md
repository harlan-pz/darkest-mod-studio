# Code signing policy

Darkest Mod Studio v0.1.0, v0.1.1, v0.1.6, v0.1.7, v0.1.8, v0.1.9, v0.1.10, v0.1.11, v0.1.12, v0.1.13, v0.1.14, v0.1.15, v0.1.16 and v0.1.17 are unsigned. We are seeking admission to the free signing program. This policy describes the release process once approved. A GitHub tag or a checksum alone does not certify a Windows publisher.

**Attribution for future approved builds**
Free code signing provided by [SignPath.io](https://about.signpath.io/), certificate by [SignPath Foundation](https://signpath.org/).

## Responsibilities

- Author, committer and reviewer — [harlan-pz](https://github.com/harlan-pz).
- Release signing approver — [harlan-pz](https://github.com/harlan-pz).
- External contributions require maintainer review, including changes to the workflow, dependencies and installer. Team members must use multi-factor authentication for GitHub and SignPath.

Only launcher releases built from reviewed commits in this repository on GitHub-hosted runners may be submitted for production signing. The maintainer checks the repository, commit, tag, product name and version before approving each request. The [release process](release/README.md) signs the application first and its Windows installer second. It excludes game files, mods and unrelated executables. If verification fails the workflow will not publish the release.

To verify a signed download, check **Properties → Digital Signatures** on the installer and the installed executable. Expect a valid signature from SignPath Foundation and a matching version. Compare the installer hash with the checksum provided on the same [release page](https://github.com/harlan-pz/darkest-mod-studio/releases). Report unexpected artifacts through the [project issue tracker](https://github.com/harlan-pz/darkest-mod-studio/issues) without attaching private saves, account details or credentials.

## Privacy policy

The launcher scans local Steam libraries, mod files and campaign saves. It keeps settings, presets, exports and backups on the computer. The application includes no analytics or telemetry and does not upload your saves to the project or to SignPath.

The GitHub and User guide buttons in Settings open the project repository and the selected language’s guide in your browser. Opening a Workshop page sends the requested mod ID to Steam. Running Steam or the game may trigger Steam Cloud synchronization under your Steam settings. If WebView2 is missing, the installer can download the runtime from Microsoft. See the [Steam Privacy Policy](https://store.steampowered.com/privacy_agreement/), [Microsoft Privacy Statement](https://privacy.microsoft.com/privacystatement) and [GitHub Privacy Statement](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement) for their services.

Uninstall Darkest Mod Studio from Windows Settings → Apps → Installed apps. Back up any data you want to keep before manually removing the launcher data folder in `%LOCALAPPDATA%\DarkestModStudio`.

## 中文说明

v0.1.0、v0.1.1、v0.1.6、v0.1.7 和 v0.1.8 均未签名。项目正在申请 SignPath Foundation 免费签名，获批后每次签名都由维护者人工审核。仅签署本仓库构建的启动器和安装包。启动器在本机处理存档和模组，不含遥测，不会向项目或签名服务上传存档。点击设置页的 GitHub 或使用说明会在浏览器中打开对应的 GitHub 页面。Steam 云同步、工坊页面和 WebView2 下载由相应服务提供。可从 Windows 已安装的应用中卸载启动器。
