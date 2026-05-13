#!/bin/sh
# Executed by the official nginx Docker entrypoint (/docker-entrypoint.d/).
# Injects R2_BASE into the frontend so the JS knows where to fetch media.
printf 'window.R2_BASE = "%s";\n' "${R2_BASE:-}" > /app/frontend/config.js
