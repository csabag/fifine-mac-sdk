# Contributing to Fifine D6 SDK

Thank you for your interest in contributing! 🎉

## How to Contribute

### Reporting Bugs

1. Check if the issue already exists in [GitHub Issues](https://github.com/yourusername/fifine-d6-sdk/issues)
2. If not, create a new issue with:
   - Clear title and description
   - Steps to reproduce
   - Expected vs actual behavior
   - OS version, Rust version
   - Device information (firmware version if known)

### Feature Requests

We'd love to hear your ideas! Open an issue labeled "enhancement" with:
- Problem you're trying to solve
- Proposed solution
- Alternative solutions you've considered
- Impact on existing code

### Pull Requests

1. **Fork the repository**
2. **Create a feature branch**: `git checkout -b feature/amazing-feature`
3. **Make your changes**
4. **Test thoroughly** on your hardware
5. **Update documentation** if needed
6. **Commit with clear messages**: `git commit -m "Add amazing feature"`
7. **Push to your fork**: `git push origin feature/amazing-feature`
8. **Open a Pull Request**

## Development Setup

```bash
# Clone your fork
git clone https://github.com/yourusername/fifine-d6-sdk.git
cd fifine-d6-sdk

# Build
cargo build

# Run tests
cargo test

# Run examples
cargo run --example load_and_animate
```

## Code Style

- Follow Rust conventions (use `cargo fmt`)
- Run `cargo clippy` before submitting
- Add comments for complex logic
- Update docs for public APIs

## Testing

- Test on real hardware before submitting
- Add unit tests for new functionality
- Document any OS-specific behavior

## Areas We Need Help

- **Windows Support**: Testing and fixing any Windows-specific issues
- **Linux Support**: udev rules, permission handling
- **Documentation**: Tutorials, guides, API docs
- **Examples**: More use cases and demos
- **Animations**: New animation types beyond the spinning cube
- **Performance**: Optimizations for faster updates
- **Error Handling**: Better error messages and recovery

## Questions?

- **GitHub Discussions**: For general questions
- **GitHub Issues**: For bugs and features
- **Discord**: [Join our server](https://discord.gg/yourserver) (optional)

## Code of Conduct

Be respectful and constructive. We're all here to learn and build cool stuff!

---

**Thank you for contributing!** 🙏
