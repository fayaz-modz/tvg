# Makefile for tvg — CLI + nvim integration (self-contained)

NVIM_CONFIG  ?= $(HOME)/.config/nvim
BIN_DIR      ?= $(HOME)/.local/bin
PARSER_DIR    = tree-sitter-tvg
PARSER_SRC    = $(PARSER_DIR)/src/parser.c
PARSER_SO     = nvim/parser/tvg.so
NVIM_DIR      = nvim
CC           ?= gcc
CFLAGS       ?= -shared -fPIC -O2

.PHONY: all build generate nvim install uninstall reset-nvim clean

all: build nvim

build:
	@echo "Building tvg CLI (includes tree-sitter parser via build.rs)..."
	cargo build --release
	@echo "Done: target/release/tvg"

generate:
	@echo "Regenerating tree-sitter parser from grammar.js..."
	cd $(PARSER_DIR) && npx tree-sitter generate
	@echo "Parser regenerated."

$(PARSER_SO): generate
	@echo "Compiling $(PARSER_SO)..."
	@mkdir -p nvim/parser
	$(CC) -o $(PARSER_SO) $(CFLAGS) $(PARSER_SRC) -I$(PARSER_DIR)/src

nvim: $(PARSER_SO)
	@echo "Installing tvg Neovim files to $(NVIM_CONFIG)..."
	@mkdir -p $(NVIM_CONFIG)/parser
	@mkdir -p $(NVIM_CONFIG)/queries/tvg
	@mkdir -p $(NVIM_CONFIG)/after/ftplugin
	@mkdir -p $(NVIM_CONFIG)/ftdetect
	cp -f $(PARSER_SO)                   $(NVIM_CONFIG)/parser/tvg.so
	cp -f $(NVIM_DIR)/queries/tvg/*.scm  $(NVIM_CONFIG)/queries/tvg/
	cp -f $(NVIM_DIR)/after/ftplugin/tvg.lua $(NVIM_CONFIG)/after/ftplugin/tvg.lua
	cp -f $(NVIM_DIR)/ftdetect/tvg.vim   $(NVIM_CONFIG)/ftdetect/tvg.vim
	@echo "tvg Neovim setup complete!"

install: build
	@echo "Installing tvg CLI to $(BIN_DIR)..."
	@mkdir -p $(BIN_DIR)
	cp -f target/release/tvg $(BIN_DIR)/tvg
	@echo "Installed tvg CLI to $(BIN_DIR)/tvg"

uninstall:
	@echo "Removing tvg CLI from $(BIN_DIR)..."
	rm -f $(BIN_DIR)/tvg
	@echo "tvg CLI removed."

reset-nvim:
	@echo "Removing tvg Neovim files from $(NVIM_CONFIG)..."
	rm -f  $(NVIM_CONFIG)/parser/tvg.so
	rm -rf $(NVIM_CONFIG)/queries/tvg
	rm -f  $(NVIM_CONFIG)/after/ftplugin/tvg.lua
	rm -f  $(NVIM_CONFIG)/ftdetect/tvg.vim

	@echo "tvg Neovim files removed."

clean:
	@echo "Cleaning build artifacts..."
	rm -f $(PARSER_SO)
	cargo clean
	@echo "Clean complete."
