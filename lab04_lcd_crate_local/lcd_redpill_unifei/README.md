# lcd-redpill-unifei

A `no_std` Rust driver for HD44780 LCD displays using a **4-bit interface**, specifically optimized for **ARM Cortex-M** architectures.

This crate is an integral part of the Master's research conducted by **Camilo Carneiro Silva** within the Graduate Program in Computer Science and Technology (**POSCOMP**) at the Federal University of Itajubá (**UNIFEI**) - Itajubá Campus.

## 🦀Features

- **Embedded-HAL 1.0**: Compatible with the latest ecosystem for Rust embedded development.
- **4-Bit Mode**: Optimized for saving GPIO pins on microcontrollers like STM32.
- **Custom Characters Support**: Easy API for CGRAM management.
- **Built-in UNIFEI Logo**: Dedicated functions to load and display the institution's logo.

## 🦀 Usage

 `Cargo.toml`:

```toml
[dependencies]
lcd-redpill-unifei = "0.1.0"
```

`main.rs`:
```rust
use lcd_redpill_unifei::Lcd;

// Initialize GPIOs and Delay
let mut lcd = Lcd::new(rs, en, d4, d5, d6, d7);
lcd.init(&mut delay);
lcd.clear(&mut delay);

// Write on the display
lcd.set_cursor(0, 0, &mut delay);
lcd.write_str("Rust & STM32", &mut delay);
```