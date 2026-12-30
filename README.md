# SRXCloud

Private single-owner cloud storage with a ChromeDisk-inspired monochrome interface.

Features: passcode sessions, multi-file uploads, nested folders, breadcrumbs, search, rename, move, favorites, soft-delete and restore, permanent deletion, image/PDF/text previews, small text-file editing, and storage usage.

## Render deployment

Durable file storage requires a paid Render web service with a persistent disk mounted at /var/data. The app writes all durable content beneath STORAGE_DIR (default /var/data/srxcloud). Render's default filesystem is ephemeral; do not use a free service for real file storage because files can disappear on restart or redeploy.

Set these environment variables in Render:
- STORAGE_DIR=/var/data/srxcloud
- SRXCLOUD_PASSCODE=<strong private passphrase>
- SESSION_SECRET=<random secret of at least 32 bytes, encoded as hex>
- MAX_FILE_SIZE=104857600 (optional; default 100 MiB)

Build: npm ci
Start: npm start
Health check: /healthz
Node: 20 or newer

A disk-backed Render service is single-instance and deploys with a short interruption. Keep independent backups of important files. Automatic disk snapshots are not an off-site backup.

## Local development

Run npm install, set STORAGE_DIR=./data, SRXCLOUD_PASSCODE and SESSION_SECRET, then run npm start. The app listens on PORT (default 10000) and binds to 0.0.0.0.

This is a single-owner workspace, not a public multi-tenant drive. Keep secrets out of Git. API routes require an authenticated session except login, session status, and health.
