# ==============================================================
# Script de Linker para o STM32F103C8T6
# Define como o compilador deve organizar a memória do MCU.
# ==============================================================

MEMORY
{
  # ================= Flash ====================================
  /* FLASH é a memória não-volátil do microcontrolador.
     É onde o programa (código) é armazenado permanentemente.
     ORIGIN: endereço inicial da memória flash
     LENGTH: tamanho da memória flash disponível */
  FLASH : ORIGIN = 0x08000000, LENGTH = 64K

  # ================= RAM ======================================
  /* RAM é a memória volátil usada para variáveis, pilha e heap.
     ORIGIN: endereço inicial da RAM
     LENGTH: tamanho da RAM disponível */
  RAM : ORIGIN = 0x20000000, LENGTH = 20K
}


