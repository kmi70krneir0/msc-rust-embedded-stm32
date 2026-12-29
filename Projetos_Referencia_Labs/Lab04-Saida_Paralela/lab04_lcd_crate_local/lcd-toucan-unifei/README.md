# lcd-toucan-unifei

A `no_std` Rust driver for HD44780 LCD displays using a **4-bit interface**, specifically optimized for **ARM Cortex-M** architectures.

Esta Crate é parte integrante da pesquisa de Mestrado conduzida por **Camilo Carneiro Silva** no âmbito do Programa de Pós-Graduação em Ciência e Tecnologia da Computação (POSCOMP) da Universidade Federal de Itajubá (UNIFEI) - Campus Itajubá.

This crate is an integral part of the Master's research conducted by **Camilo Carneiro Silva** within the Graduate Program in Computer Science and Technology (**POSCOMP**) at the Federal University of Itajubá (UNIFEI) - Itajubá Campus.

## Créditos e Reconhecimento / Credits

Esta Crate em Rust é um port, desenvolvido por Camilo Carneiro Silva, direto da biblioteca original desenvolvida em C pelo: Prof. Rodrigo Maximiano Antunes de Almeida, docente da Universidade Federal de Itajubá (UNIFEI) - Campus Itajubá.

This Rust crate is a Rust port by Camilo Carneiro Silva of the original C library developed by Prof. Rodrigo Maximiano Antunes de Almeida, professor at UNIFEI.

## 🦀 Features

- **Embedded-HAL 1.0**: Compatible with the latest ecosystem for Rust embedded development.
- **4-Bit Mode**: Optimized for saving GPIO pins on microcontrollers like STM32.
- **Custom Characters Support**: Easy API for CGRAM management.
- **Built-in UNIFEI Logo**: Dedicated functions to load and display the institution's logo.

## 🦀 Usage

Add the crate to your `Cargo.toml`:

```toml
[dependencies]
lcd-toucan-unifei = "0.1.3"
```

Example:

```rust
use lcd_toucan_unifei::Lcd;

// Initialize GPIOs and Delay.
let mut lcd = Lcd::new(rs, en, d4, d5, d6, d7);
lcd.init(&mut delay);
lcd.clear(&mut delay);

// Write on the display.
lcd.set_cursor(0, 0, &mut delay);
lcd.write_str("Rust & STM32", &mut delay);
```

## 📜 Licença / License

Este projeto é licenciado sob a **GNU General Public License v3.0** (`GPL-3.0-or-later`). Consulte o arquivo `LICENSE` para obter o texto completo da licença.
