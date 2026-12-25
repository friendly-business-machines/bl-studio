# BL Studio Server

The executable contains the editor and both BLKit snapshots. Install Git on
Linux with glibc 2.39 or newer. Run `./bl-studio-server --version` to check
the installation. For a private preview run `./bl-studio-server` in a writable
directory and visit http://127.0.0.1:8080. Preview data lives in ./data.

## Hosted installation

Use one instance and one private persistent directory. Choose either method.

- Copy the binary to /usr/local/bin, example.env to /etc/bl-studio.env
  and bl-studio.service to /etc/systemd/system. Set your HTTPS origin in
  the environment file. Run `systemctl daemon-reload` and
  `systemctl enable --now bl-studio`.
- For Docker Compose set BL_STUDIO_VERSION to the version without the v
  and BL_STUDIO_ORIGIN to the public HTTPS origin in .env alongside
  compose.yaml. To use the matching downloaded image, run
  `docker load -i bl-studio-container-VERSION-linux-ARCH.tar.gz` first.
  Otherwise Compose pulls the same version from GHCR.
  Run `docker compose up -d`. Git is included in the image.
  Keep the same Compose project name and its workspaces volume across upgrades.

Configure Caddy on the host using Caddyfile.example with your own domain,
account IDs and password hashes. Keep the backend private. Only the trusted
proxy may connect to port 8080 and set X-BL-User. Do not share the
container network with untrusted workloads. Check /healthz on loopback.

Stop the service and back up the complete workspace directory or volume
before upgrading. It may include credentials. Replace the binary or change
the image version, restart and verify saved files and history. For rollback
restore the matching backup and version. Restarting discards the job queue.
Codex and the isolated compilation runner are optional and omitted.

See https://github.com/friendly-business-machines/bl-studio for sources
and the deployment guide. Make the corresponding source available to users.
