#!/bin/sh
# Executed by the official nginx Docker entrypoint (/docker-entrypoint.d/).
# Injects runtime config into the frontend (R2_BASE, SCENARIO_VERSION).
printf 'window.R2_BASE = "%s";\nwindow.SCENARIO_VERSION = "%s";\n' "${R2_BASE:-}" "${SCENARIO_VERSION:-v1}" > /app/frontend/config.js
