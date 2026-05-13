.PHONY: generate-placeholders upload-placeholders download-assets dev clean-placeholders

generate-placeholders:
	@bash scripts/generate-placeholders.sh

upload-placeholders:
	@echo "Uploading placeholder assets to R2 bucket loffre-media..."
	@for f in assets/placeholder/*.mp4 assets/placeholder/*.mp3; do \
	  echo "  ↑ $$(basename $$f)"; \
	  wrangler r2 object put loffre-media/$$(basename $$f) --file $$f --remote; \
	done
	@echo "Done."

download-assets:
	@echo "Downloading production assets from R2..."
	@mkdir -p assets/videos
	@for name in intro loop orgueil amour doute peur mefiance; do \
	  wrangler r2 object get loffre-media/$$name.mp4 --file assets/videos/$$name.mp4 --remote; \
	done
	@wrangler r2 object get loffre-media/beat_f.mp3 --file assets/videos/beat_f.mp3 --remote
	@echo "Done. Files in assets/videos/:"
	@ls -lh assets/videos/

dev:
	docker compose -f docker-compose.local.yml up --build

clean-placeholders:
	rm -f assets/placeholder/*.mp4 assets/placeholder/*.mp3
