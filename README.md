<div align="center">

  <h1>Dimensionamento da Complexidade Cognitiva pela Taxonomia Revisada de Bloom:<br>Avaliação do Efeito Atenuante das Notas da Linguagem</h1>
  <h2>Desenvolvimento e Avaliação de um Curso de <br>🦀Rust Embarcado</h2>
  <p>
    <strong>Universidade Federal de Itajubá (UNIFEI)</strong><br>
    Programa de Pós-Graduação em Ciência e Tecnologia da Computação (PPG-CTC)
  </p>
</div>

<p align="center">

&#x20; <a href="https://www.rust-lang.org/"><img alt="Rust" src="https://img.shields.io/badge/language-Rust-orange.svg"></a>

&#x20; <a href="https://www.st.com/en/microcontrollers-microprocessors/stm32f103c8.html"><img alt="STM32F103C8" src="https://img.shields.io/badge/target-STM32F103C8-blue.svg"></a>

&#x20; <a href="https://crates.io/crates/lcd-toucan-unifei/0.1.3"><img alt="Crates.io" src="https://img.shields.io/crates/v/lcd-toucan-unifei.svg?color=yellow"></a>

&#x20; <a href="https://www.journaluniversitas.com/index.php/revista/article/view/1010"><img alt="TOUCAN" src="https://img.shields.io/badge/platform-TOUCAN-brightgreen.svg"></a>

&#x20; <a href="https://ppg-ctc.unifei.edu.br/"><img alt="UNIFEI" src="https://img.shields.io/badge/UNIFEI-PPG--CTC-red.svg"></a>

</p>


Este repositório contém todo o material técnico, pedagógico e experimental desenvolvido por Camilo Carneiro Silva para a pesquisa de Mestrado Acadêmico do **Programa de Pós-Graduação em Ciência e Tecnologia da Computação (PPG-CTC)** da **Universidade Federal de Itajubá (UNIFEI)**.


## Visão Geral e Objeto de Pesquisa


O planejamento de disciplinas práticas em Engenharia e Computação enfrenta o desafio de calibrar o nível de exigência dos roteiros instrucionais de modo a evitar **saltos cognitivos bruscos**. A sobrecarga simultânea de sintaxe, ferramentas e abstrações em roteiros práticos tende a gerar frustração, bloqueios e elevado atrito no aprendizado.


### 🔬 O Objeto Científico

A contribuição central deste trabalho consiste em propor, aplicar e auditar uma metodologia de engenharia instrucional voltada a dimensionar e a suavizar a complexidade cognitiva de roteiros laboratoriais. O dimensionamento apoia-se na **Taxonomia Revisada de Bloom** (ANDERSON et al., 2001) e em uma **Heurística Multiplicativa de Pontuação** alinhada à adotada no Projeto Pedagógico do Curso de Engenharia Eletrônica da Universidade Federal de Itajubá (ALMEIDA et al., 2021). A suavização é obtida por um conjunto de artefatos incorporados, desde a concepção do material: as **Notas da Linguagem**, apresentadas em quadro próprio, diluídas no corpo do roteiro ou nos comentários do código; os trechos de código resolvidos e comentados, que servem de escada instrucional ao iniciante; e os rótulos de sinalização, como "Atenção" e "Observe", ou qualquer outro farol capaz de direcionar o aluno para as exigências da atividade. 

O método associa:

1. **A Taxonomia Revisada de Bloom (TRB):** Mapeamento bidimensional dos objetivos de aprendizagem (Dimensão do Processo Cognitivo × Dimensão do Conhecimento).
2. **Uma Heurística Multiplicativa de Pontuação:** Alinhada ao Projeto Pedagógico de Engenharia Eletrônica da UNIFEI (Almeida et al., 2021), calculando a exigência numérica por meio de $$\\text{Índice} = \\text{Nível Cognitivo} \\times \\text{Fator do Conhecimento}$$.
3. **As "Notas da Linguagem":** Mecanismo de redução de carga cognitiva baseado em blocos sintáticos de apoio integrados aos roteiros desde a concepção instrucional inicial, desenhados para conter picos procedimentais e de análise em tempo de projeto.

Esses artefatos não têm densidade fixa: concentram-se nos laboratórios iniciais e rareiam nos finais, à medida que o estudante dispensa o apoio. O que a metodologia propõe, portanto, não é apenas medir a dificuldade de um roteiro, mas intervir sobre ela desde a concepção do material e verificar, em seguida, o efeito dessa intervenção.

### O Veículo Experimental: Rust Bare-Metal na Plataforma TOUCAN


Para submeter a abordagem pedagógica a um **teste de estresse máximo e de alta barreira técnica**, escolheu-se a programação de microcontroladores ARM Cortex-M3 (STM32F103C8T6) sem sistema operacional (`#!\\\[no\\\_std]`) na linguagem **Rust**.

A linguagem Rust foi adotada intencionalmente pela sua semântica rigorosa — exigindo o domínio de *ownership*, *borrowing*, *lifetimes*, *traits*, *generics* e abstrações de hardware em tempo de compilação (PAC/HAL). A premissa instrucional é que, se o método for capaz de conter e suavizar a curva de complexidade em um ambiente reconhecidamente denso como o Rust *bare-metal*, fica demonstrada a sua eficácia e generalizabilidade para disciplinas práticas de engenharia.



## 📂 Estrutura do Repositório


```text
msc-rust-embedded-stm32/
├── .cargo/                     # Configurações globais do Cargo (runner probe-rs)
├── doc/                        # Dissertação completa e artigo publicado
│   ├── Dissertacao\\\_Mestrado\\\_UNIFEI.pdf
│   └── artigo-ensino-rust-embarcados.pdf
├── guias/                      # Guias práticos dos 8 laboratórios e Guia Rápido
│   ├── Guia\\\_Rust.pdf           # Guia Rápido de Rust para suporte sintático
│   └── Lab01.pdf ... Lab08.pdf # Roteiros instrucionais com "Notas da Linguagem"
├── laboratorios/               # Projetos Rust das soluções de referência (Workspace)
│   ├── lab01\\\_hello\\\_world/      # Setup, Toolchain, RTT e Blink em PC13/PA0
│   ├── lab02\\\_teclado/          # Entradas digitais, Pull-up, Debounce e FSM (enum/match)
│   ├── lab03\\\_timer/            # SysTick, TIM2, Delay estático e Modularização (mod/pub)
│   ├── lab04\\\_lcd\\\_crate/        # Barramento paralelo, JTAG/AFIO, Cargo Workspaces e LCD
│   ├── lab05\\\_pot\\\_adc/          # ADC 12-bits, Formatação sem Heap (heapless) e Generics
│   ├── lab06\\\_buzzer\\\_pwm/       # PWM em TIM3, Mapeamento físico, Closures e Fugit
│   ├── lab07\\\_serial/           # USART1, Split de periférico e Polling Não-Bloqueante (Result)
│   └── lab08\\\_rtic/             # Concorrência reativa, RTIC, Tarefas e Seção Crítica ICPP (.lock())
├── crates/                     # Crates desenvolvidas para a pesquisa
│   └── lcd-redpill-unifei/     # Driver do Display LCD HD44780 em modo 4 bits (embedded-hal)
├── pesquisas/                  # Questionários de coleta de dados e respostas anônimas
│   ├── Formulario\\\_Pesquisa.pdf # Instrumento de coleta de dados (Anexo A)
│   └── anotacoes\\\_campo.txt     # Registros de campo e diário do instrutor
├── Embed.toml                  # Configuração de gravação e RTT via cargo-embed
├── memory.x                    # Script de alocação de memória (Flash 64K, RAM 20K)
└── README.md                   # Documentação principal do repositório
```

## A Crate `lcd-redpill-unifei` (`v0.2.0` / `v0.1.0`)


Um dos artefatos técnicos de software mantidos neste repositório é a library crate [**`lcd-redpill-unifei`**](https://crates.io/crates/lcd-redpill-unifei), publicada no [**Crates.io**](https://crates.io/).

* 🦀 **Origem e Papel Pedagógico:** Esta *crate* é um **port em Rust** desenvolvido por **Camilo Carneiro Silva**, fruto da reescrita e modernização do *driver* original em C criado pelo **Prof. Rodrigo Maximiano Antunes de Almeida** para o controle do display LCD HD44780 na placa de expansão Red Pill / Shield TOUCAN da UNIFEI.
* 📦 **Arquitetura:** A biblioteca encapsula o protocolo paralelo em modo de 4 bits sobre as *traits* genéricas da `embedded-hal` (`OutputPin` e `DelayNs`), garantindo abstração de custo zero e eliminando o acesso direto a registradores na aplicação.
* 🔄 **Uso nos Laboratórios:**

  * No **Lab 04 (Parte 2)**, a biblioteca é integrada via *Cargo Workspace* local (`path = "../lcd-redpill-unifei"`).
  * Do **Lab 05 ao Lab 08**, ela passa a ser importada diretamente do repositório oficial de pacotes (`lcd-redpill-unifei = "0.1.0"` / `v0.2.0`).


## 📊 Matriz Didática dos 8 Laboratórios e Auditoria da TRB

A tabela a seguir apresenta a progressão dos laboratórios, sintetizando os componentes da **Plataforma TOUCAN**, o avanço nas abstrações de **Rust**, e a auditoria teórica do efeito atenuante das **"Notas da Linguagem"**:

|Lab|Tema Principal|Periféricos TOUCAN|Constructos \& Crates Rust|Pico Original|Pico Atenuado (\*)|Recurso Atenuante|
|:-:|-|-|-|:-:|:-:|-|
|**01** 🦀|Setup \& Saída Digital|LED Onboard (PC13) e LED D1 (PA0)|`#!\\\[no\\\_std]`, `entry`, RTT, `stm32f1xx-hal`|**3C (6,0)**|**3B\* (4,5)**|Comandos e projeto base no guia|
|**02** 🕹️|Entradas \& FSM|Botões `sw\\\_up`/`sw\\\_down` (PB12/PB13)|`enum`, `match`, `if let`, *Debounce* por software|**3C (6,0)**|**3B\* (4,5)**|Sintaxes de `enum`/`match` nas notas|
|**03** ⏱️|Temporização \& Módulos|Timers SysTick e TIM2 (16 bits)|Sistema de módulos (`mod`, `pub`, `use`), `struct`, `impl`|**3B (4,5)**|**2B\* (3,0)**|Estrutura de arquivos e escopos|
|**04** 📟|Saída Paralela \& LCD|Display LCD 16x2, AFIO (JTAG)|Cargo Workspaces, `lcd-redpill-unifei`, `disable\\\_jtag`|**3C (6,0)**|**3B\* (4,5)**|Trecho de AFIO e inicialização pronta|
|**05** 🎛️|ADC \& Formatação|Potenciômetro em PB1 (ADC1\_IN9)|`heapless::String`, `write!`, *Generics*, *Traits*, *Lifetimes*|**4B (6,0)**|**3B\* (4,5)**|Exemplos de `heapless` e *traits* nas notas|
|**06** 🔊|PWM \& Tipagem Física|Buzzer piezoelétrico em PB0 (TIM3\_CH3)|*Closures*, *Extension Traits*, `fugit` (`1.kHz()`, `Hz()`)|**3C (6,0)**|**3B\* (4,5)**|Fórmula pronta e sintaxe de *closures*|
|**07** 📻|USART \& E/S Assíncrona|Interface Serial (PA9/TX1, PA10/RX1)|`serial.split()`, `Result<T, E>`, `nb::Error::WouldBlock`|**4B (6,0)**|**3B\* (4,5)**|Modelo de `match` com `WouldBlock`|
|**08** ⚡|Concorrência Reativa|Integração Completa TOUCAN|*Framework* RTIC (`#\\\[app]`), `Shared`, `Local`, `.lock()` ICPP|**4B (6,0)**|**3B\* (4,5)**|Esqueleto de RTIC e seções críticas|

> [!NOTE]
> A auditoria teórica comprova que as "Notas da Linguagem" reduziram a complexidade de 17 dos 30 objetivos (56,7%), contendo o teto de exigência procedimental (3C = 6,0) no patamar aplicado conceitual (3B\* = 4,5) em toda a sequência.



## Como Compilar e Executar os Laboratórios

### 

### Pré-requisitos de Hardware

* 1x Placa de Desenvolvimento **Blue Pill** (STM32F103C8T6).
* 1x Shield / Placa de Expansão **TOUCAN** (Red Pill).
* 1x Sonda de Depuração Hardware **ST-Link V2** (conexão via interface SWD: GND, 3V3, SWDIO/PA13, SWCLK/PA14).

### 

### 🛠️ Configuração da Toolchain Rust



Instale o *target* de compilação cruzada para a arquitetura ARM Cortex-M3 e a suíte de gravação `probe-rs`:



```bash
# Adiciona o target bare-metal ARM Cortex-M3
rustup target add thumbv7m-none-eabi


# Instala a suíte probe-rs (cargo-embed e cargo-flash)
cargo install probe-rs-tools --locked
```

### Executando um Laboratório (Exemplo: Lab 01)


Navegue até o diretório do laboratório desejado e utilize o `cargo-embed` para compilar, gravar a Flash e abrir a sessão RTT interativa:


```bash
cd laboratorios/lab01_hello_world

# Conecte a placa via ST-Link V2 e rode
cargo embed --release
```


## 📈 Principais Achados do Estudo Piloto (N = 14)

O método instrucional foi avaliado em um estudo piloto com 14 graduandos de Engenharia da Computação e Engenharia de Controle e Automação da UNIFEI:

* 🎓 **Aprovação do Suporte:** **90% dos participantes** aprovaram as "Notas da Linguagem" (60% consideraram *Essenciais* para a resolução e 30% consideraram *Úteis* para sanar dúvidas).
* 📋 **Clareza dos Roteiros:** A clareza média percebida manteve-se **sempre acima do limiar neutro (3,0 = Indiferente)** em todos os laboratórios (variando de 4,37 no Lab 1 a 3,19 no Lab 5 na escala Likert de 1 a 5).
* 🔍 **Divergência Teoria vs. Prática:** A dificuldade percebida cresceu do Lab 1 (2,46) ao Lab 5 (4,00). O estudo revelou que o atrito empírico decorreu da condensação temporal do piloto (3 dias), de lacunas prévias em eletrônica digital e da densidade de abstrações da linguagem Rust (`heapless`, *Generics*, *Traits* e *Lifetimes*), fornecendo insumos para diretrizes de calibração em turmas futuras.


## 📜 Citação Acadêmica


Se este material, os roteiros ou a *crate* `lcd-redpill-unifei` forem úteis para sua pesquisa ou disciplina, por favor cite o trabalho:


```bibtex
@mastersthesis{silva2026dimensionamento,
  author       = {Camilo Carneiro Silva},
  title        = {Dimensionamento de Complexidade Cognitiva com a Taxonomia de Bloom: Desenvolvimento e Avaliação de um Curso de Rust Embarcado},
  school       = {Universidade Federal de Itajubá (UNIFEI)},
  year         = {2026},
  type         = {Dissertação (Mestrado em Ciência da Computação)},
  address      = {Itajubá, MG, Brasil},
  advisor      = {Rodrigo Maximiano Antunes de Almeida}
}
```


## 👨‍💻 Autor e Orientador

* 👨‍💻 **Autor:** Camilo Carneiro Silva ([`@kmi70krneir0`](https://github.com/kmi70krneir0)) - *Mestrando em Ciência da Computação (UNIFEI)*
* 🎓 **Orientador:** Prof. Rodrigo Maximiano Antunes de Almeida - *Universidade Federal de Itajubá (UNIFEI)*
* 🏛️ **Instituição:** Universidade Federal de Itajubá - UNIFEI | Instituto de Engenharia de Sistemas e Tecnologia da Informação (IESTI)

