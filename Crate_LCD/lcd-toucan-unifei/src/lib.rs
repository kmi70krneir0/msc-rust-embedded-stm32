// Copyright (C) 2026 Camilo Carneiro Silva
// Crate: lcd-toucan-unifei
//
// Este software é um port em Rust, desenvolvido por Camilo Carneiro Silva, 
// de uma biblioteca originalmente escrita em C desenvolvida pelo
// Prof. Rodrigo Maximiano Antunes de Almeida (Docente na UNIFEI - Universidade Federal de Itajubá).
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

#![no_std]

use embedded_hal::digital::OutputPin;
use embedded_hal::delay::DelayNs;

/// Estrutura principal que gerencia os pinos do LCD
pub struct Lcd<RS, EN, D4, D5, D6, D7> {
    rs: RS,
    en: EN,
    d4: D4,
    d5: D5,
    d6: D6,
    d7: D7,
}
/// Definição de caracteres personalizados (6 blocos) que formam o logo da UNIFEI
const LOGO_UNIFEI: [u8; 48] = [
    0x01, 0x03, 0x03, 0x0E, 0x1C, 0x18, 0x08, 0x08, // Char 0
    0x11, 0x1F, 0x00, 0x01, 0x1F, 0x12, 0x14, 0x1F, // Char 1
    0x10, 0x18, 0x18, 0x0E, 0x07, 0x03, 0x02, 0x02, // Char 2
    0x08, 0x18, 0x1C, 0x0E, 0x03, 0x03, 0x01, 0x00, // Char 3
    0x12, 0x14, 0x1F, 0x08, 0x00, 0x1F, 0x11, 0x00, // Char 4
    0x02, 0x03, 0x07, 0x0E, 0x18, 0x18, 0x10, 0x00  // Char 5
];


impl<RS, EN, D4, D5, D6, D7> Lcd<RS, EN, D4, D5, D6, D7>
where
    RS: OutputPin,
    EN: OutputPin,
    D4: OutputPin,
    D5: OutputPin,
    D6: OutputPin,
    D7: OutputPin,
{
    /// Cria uma nova instância do LCD associando os pinos físicos
    pub fn new(rs: RS, en: EN, d4: D4, d5: D5, d6: D6, d7: D7) -> Self {
        Self { rs, en, d4, d5, d6, d7 }
    }
    /// Gera o pulso de clock no pino Enable para o LCD processar os dados
    fn pulse_enable(&mut self) {
        self.en.set_high().ok();
        cortex_m::asm::delay(100);
        // cortex_m::asm::nop();
        self.en.set_low().ok();
        cortex_m::asm::delay(100);
    }
    /// Envia 4 bits (nibble) para o LCD e define se é Comando (RS low) ou Dado (RS high)
    fn push_nibble(&mut self, value: u8, is_data: bool) {
        if is_data {
            self.rs.set_high().ok();
        } else {
            self.rs.set_low().ok();
        }

        if value & 0x10 != 0 { self.d4.set_high().ok(); } else { self.d4.set_low().ok(); }
        if value & 0x20 != 0 { self.d5.set_high().ok(); } else { self.d5.set_low().ok(); }
        if value & 0x40 != 0 { self.d6.set_high().ok(); } else { self.d6.set_low().ok(); }
        if value & 0x80 != 0 { self.d7.set_high().ok(); } else { self.d7.set_low().ok(); }

        self.pulse_enable();
    }
    /// Divide um byte em dois nibbles para transmissão em modo 4 bits
    fn push_byte(&mut self, value: u8, is_data: bool) {
        let upper = value & 0xF0;
        let lower = (value << 4) & 0xF0;

        self.push_nibble(upper, is_data);
        self.push_nibble(lower, is_data);
    }
    /// Sequência de inicialização padrão para o controlador HD44780 em modo 4 bits
    pub fn init(&mut self, delay: &mut impl DelayNs) {
        delay.delay_us(50000); // Espera o LCD estabilizar após energizar

        // Sequencia para resetar e entrar em modo 4 bits
        self.push_nibble(0x30, false);
        delay.delay_us(5000);

        self.push_nibble(0x30, false);
        delay.delay_us(200);

        self.push_nibble(0x30, false);
        delay.delay_us(200);

        self.push_nibble(0x20, false);
        delay.delay_us(200);

        self.command(0x28, delay); // Config: 2 linhas
        self.command(0x06, delay); // Cursor: move p/ a direita
        self.command(0x0C, delay); // Display: ligado, s/ cursor piscando
        self.command(0x01, delay); // // Limpa o display
    }
    /// Envia um comando de instrução ao LCD
    pub fn command(&mut self, value: u8, delay: &mut impl DelayNs) {
        self.push_byte(value, false);
        delay.delay_us(100);
    }
    /// Envia um caractere (dado) para ser exibido
    pub fn data(&mut self, value: u8, delay: &mut impl DelayNs) {
        self.push_byte(value, true);
        delay.delay_us(50);
    }
    /// Escreve uma string completa no display
    pub fn write_str(&mut self, s: &str, delay: &mut impl DelayNs) {
        for b in s.bytes() {
            self.data(b, delay);
        }
    }
    /// Posiciona o cursor em uma coordenada (linha, coluna) específica
    pub fn set_cursor(&mut self, row: u8, col: u8, delay: &mut impl DelayNs) {
        let addr = match row {
            0 => 0x00 + col, // Endereço da 1ª linha
            1 => 0x40 + col, // Endereço da 2ª linha
            _ => 0x00,
        };

        self.command(0x80 | addr, delay);
    }
    /// Limpa o display e aguarda o tempo necessário para o processamento
    pub fn clear(&mut self, delay: &mut impl DelayNs) {
        self.command(0x01, delay);
        delay.delay_ms(2u32);
    }
    /// Carrega os caracteres customizados do logo na CGRAM do LCD
    pub fn load_custom_logo(&mut self, delay: &mut impl DelayNs) {
        self.command(0x40, delay); // Endereço inicial da CGRAM
        for &byte in LOGO_UNIFEI.iter() {
            self.data(byte, delay);
        }
        // Retorna para a memória de tela (DDRAM - (Display Data RAM))
        self.command(0x80, delay);
    }

    /// Renderiza os 6 caracteres customizados formando o logo da UNIFEI na coluna setada
    pub fn write_unifei_logo(&mut self, column: u8, delay: &mut impl DelayNs) {
        // Linha superior (3 blocos)
        self.set_cursor(0, column, delay);
        self.data(0, delay);
        self.data(1, delay);
        self.data(2, delay);

        // Linha inferior (3 blocos)
        self.set_cursor(1, column, delay);
        self.data(3, delay);
        self.data(4, delay);
        self.data(5, delay);
    }
}
