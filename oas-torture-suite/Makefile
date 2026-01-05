.PHONY: help lint-rules test-rules

help:
	@echo "Available targets:"
	@echo "  make lint-rules    - Validate rule catalog YAML"
	@echo "  make test-rules    - Run linter on all rule catalogs"

lint-rules:
	@./rules/lint-rules.sh

test-rules: lint-rules
