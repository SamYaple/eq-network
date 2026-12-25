# Let sso_verify_tls = False connect to a server with an RSA certificate

**What was wrong.** `docs/backend-protocol.md` says that `sso_verify_tls=false` switches the check of the certificate off. With a server whose certificate has an RSA key, as `openssl req -x509` makes by default, the connection still failed. The client offered three signature schemes, and TLS 1.3 allows none of them for an RSA key.

**What changes.** With this setting, the client offers every scheme its TLS library knows. The certificate is checked as before in all other cases. Local accounts are not touched.

**Compatibility.** Existing settings and backends keep working. The messages to an SSO backend stay the same.

**Tests and checks.** I connected to a small TLS server on the same machine, with a certificate from `openssl req -x509 -newkey rsa:2048`:

| `sso_verify_tls` | Before | After |
| --- | --- | --- |
| `false`, RSA certificate | `HandshakeFailure` | connected |
| `false`, ECDSA certificate | connected | connected |
| `true`, either one | refused | refused |

The new unit test looks for the scheme that TLS 1.3 uses with RSA keys, and fails with the old list. On Linux, at caeb3e2, the format check, Clippy with `-D warnings` and all 212 workspace tests pass. On Windows, before the last rebase, Clippy and all 214 workspace tests pass too. The interface is unchanged, so I did not run its tests.

**Not checked.** A login through a real SSO backend with such a certificate.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
