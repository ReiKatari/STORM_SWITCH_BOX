# Security Policy

## Supported Versions

Only the latest release series receives security fixes and binary updates:

| Version | Supported |
| ------- | --------- |
| 10.7.x  | Yes       |
| < 10.7  | No (EOL)  |

## Local HTTP / IPC Threat Model

STORM SWITCH BOX embeds a local `axum` HTTP/SSE server bound strictly to `127.0.0.1` on an ephemeral port to serve the WebView UI (`tao`/`wry` on Windows, `WebView` on Android):

- **Host Header Verification**: Requests with a mismatched `Host` header are rejected (`403 Forbidden`) to prevent DNS rebinding attacks.
- **Per-Session Authentication**: On launch, a 32-byte cryptographic random token is generated. Root HTML access sets an `HttpOnly; SameSite=Strict` session cookie (`storm_sid`), and all API/IPC/SSE endpoints require either that cookie or the `x-storm-token` header.
- **Content Security Policy & Content-Type Sniffing**: `index.html` enforces `default-src 'self'`, `object-src 'none'`, `base-uri 'none'`, `frame-ancestors 'none'`, and `X-Content-Type-Options: nosniff`.
- **Credential Storage**: Stored passwords and cookies on Windows are protected with Windows DPAPI (`CryptProtectData`) per-user encryption rather than plaintext configuration files.
- **Code Signing**: Official Windows executables and installer packages are Authenticode-signed (`CN=STORM TEAM`, `STORM_SERTIFICATE.cer`), and official Android APKs are signed with v1/v2/v3 APK signatures.

## Verifying Release Artifacts (SHA-256)

Every release publishes `SHA256SUMS.txt` covering `Setup.exe`, `Portable.zip`, `.apk`, and `_LEGACY.apk`.

On Windows (PowerShell):

```powershell
Get-FileHash -Algorithm SHA256 .\STORM_SWITCH_BOX_10.7.0_Setup.exe
```

On Linux / macOS:

```bash
sha256sum -c SHA256SUMS.txt
```

## Reporting a Vulnerability

Please report security vulnerabilities responsibly rather than opening public exploit threads:

1. Use **GitHub Security Advisories** ("Report a vulnerability") at `https://github.com/ReiKatari/STORM_SWITCH_BOX/security/advisories/new`.
2. If advisories are unavailable for your report, open a minimal issue at `https://github.com/ReiKatari/STORM_SWITCH_BOX/issues` requesting private contact without posting exploit payloads.
3. Include affected version, platform (Windows x64 or Android), reproduction steps, and impact assessment.
