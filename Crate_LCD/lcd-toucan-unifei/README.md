# lcd-toucan-unifei

A `no\\\\\\\\\\\\\\\_std` Rust driver for HD44780 LCD displays using a **4-bit interface**, specifically optimized for **ARM Cortex-M** architectures.

This crate is an integral part of the Master's research conducted by **Camilo Carneiro Silva** within the Graduate Program in Computer Science and Technology (**POSCOMP**) at the Federal University of Itajubá (**UNIFEI**) - Itajubá Campus.

## 👨‍🏫 Créditos e Reconhecimento / Credits

Este projeto em Rust é um port de uma biblioteca, desenvolvido por Camilo Carneiro Silva, escrita originalmente em C desenvolvida pelo Prof. Rodrigo Maximiano Antunes de Almeida, docente e pesquisador da Universidade Federal de Itajubá (UNIFEI). Expressamos nosso sincero agradecimento e reconhecimento ao professor por sua contribuição fundamental ao ensino e desenvolvimento de sistemas embarcados.

*(This Rust crate is a Rust port by Camilo Carneiro Silva of the original C library developed by Prof. Rodrigo Maximiano Antunes de Almeida, professor at UNIFEI).*

## 🦀 Features

* **Embedded-HAL 1.0**: Compatible with the latest ecosystem for Rust embedded development.
* **4-Bit Mode**: Optimized for saving GPIO pins on microcontrollers like STM32.
* **Custom Characters Support**: Easy API for CGRAM management.
* **Built-in UNIFEI Logo**: Dedicated functions to load and display the institution's logo.

## 🦀 Usage

`Cargo.toml`:

```toml
\\\\\\\\\\\\\\\[dependencies]
lcd\\-toucan\\-unifei = "0.1.0"
```

`main.rs`:

```rust
use lcd\\\\\\\\\\\\\\\_toucan\\\\\\\\\\\\\\\_unifei::Lcd;

// Initialize GPIOs and Delay
let mut lcd = Lcd::new(rs, en, d4, d5, d6, d7);
lcd.init(\\\\\\\\\\\\\\\&mut delay);
lcd.clear(\\\\\\\\\\\\\\\&mut delay);

// Write on the display
lcd.set\\\\\\\\\\\\\\\_cursor(0, 0, \\\\\\\\\\\\\\\&mut delay);
lcd.write\\\\\\\\\\\\\\\_str("Rust \\\\\\\\\\\\\\\& STM32", \\\\\\\\\\\\\\\&mut delay);
```

## 📜 Licença / License

Este projeto é licenciado sob a **GNU General Public License v3.0** (`GPL-3.0-or-later`). Consulte o arquivo `LICENSE` para obter o texto completo da licença.

