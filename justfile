# Serve the site from a VM using the hostname 10.0.2.15 (default recipe)
serve-vm:
    mdbook serve --hostname 10.0.2.15

# `RUSTC_BOOTSTRAP=1` enables checking doctests' `compile_fail` error codes on a stable toolchain,
# but also allows use of unstable features, so run both with and without to ensure that the expected
# errors are generated but that no unstable features are used (the playground compiles on stable)
[doc('Test Rust code blocks, including checking `compile_fail` error codes')]
test:
    mdbook test
    RUSTC_BOOTSTRAP=1 mdbook test

# Check spelling with Codebook
spell-check:
    git ls-files -z | xargs -0 codebook-lsp lint

# Remove the built book and generated RSS feed
clean:
    mdbook clean
    rm -f src/feed.xml
