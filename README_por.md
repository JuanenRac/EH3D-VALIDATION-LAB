<!-- =============================================================================
EH3D-VALIDATION-LAB
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_VALIDATION_LAB_BANNER.svg" alt="EH3D-VALIDATION-LAB banner" width="100%">
</p>

# <img src="images/brand/png/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-VALIDATION-LAB

<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | 🇵🇹 <b>Português</b></p>

### EH3D-VALIDATION-LAB: o ambiente de testes da família PHOENIX: manifestos de ficheiros de referência com cópias redundantes, falhas classificadas e uma barreira que impede que uma taxa medida baixe. Código inicial.

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Rust%20%2B%20Python-blue.svg" alt="Rust and Python">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Tests-262-2EA043.svg" alt="Tests">
  <img src="https://img.shields.io/badge/Version-0.1.0-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-scaffolding-FFB020.svg" alt="Maturity">
</p>

---

**Verificação de honestidade - o que funciona hoje:** uma pequena biblioteca Rust com linha de comandos que escreve e verifica o manifesto de somas de controlo de um conjunto de referência contra cópias redundantes, lê ficheiros de resultados em que toda a falha tem de levar uma classe e compara uma execução com uma base de partida através de uma barreira. Tem 258 testes próprios, que passam num computador. Só foi usada com dados criados pelos seus próprios testes: nunca com um corpus real nem com um conjunto de referência real. Não lê nenhum ficheiro de projeto, não executa nenhuma ferramenta de referência e ainda não recolhe por si a saída de nenhuma ferramenta de projeto. A comparação com ficheiros de referência (`oracle`) compara, verificação a verificação, os valores escritos num ficheiro de referência e num ficheiro observado. Os testes de invariantes não existem, e o redutor de casos (`reduce`) e `anonymise` só correram com casos feitos pelos próprios testes. Consegue ainda fazer uma cópia nova e limpa com os ficheiros intactos de cópias danificadas (`rebuild`) e escrever o resultado da barreira como documento nas oito línguas da suite (`gate-report --lang`). `observed` transforma os valores de um estudo do explorador de desenho num ficheiro de observados que o `oracle` lê.

---

> **Estado de segurança (safety) e de segurança informática:** este repositório está nos primeiros passos e não é um sistema de segurança (safety). Nada do que está escrito aqui substitui os limites, os bloqueios e a paragem de emergência da máquina e do seu controlador.

## 📋 Num relance

| | |
|---|---|
| Versão | `0.1.0` |
| Maturidade | Estrutura inicial |
| Testes | 262 |
| Tecnologias | Rust, Python 3.10+ |
| Em hardware real | Ainda não executado em hardware |

**Ir para:** [Visão geral](#-visão-geral) · [Arquitetura](#-arquitetura) · [Início rápido](#-início-rápido) · [Testes](#-testes) · [Estrutura do repositório](#-estrutura-do-repositório) · [Projetos relacionados](#-projetos-relacionados)

## 🚦 Estado do projeto

Cada linha é uma parte deste repositório e a luz diz até onde chega hoje. É escrita com o que o repositório consegue demonstrar (testes, compilações, execuções), não com o que está previsto.

🟢 Feito e verificado · 🟡 Funciona, com limites conhecidos · 🟠 Feito a meio ou ainda por verificar · 🔴 Por fazer ou a não funcionar

| Área | Estado | O que significa aqui |
|---|---|---|
| Verificações do repositório | 🟡 | A verificação do repositório, a das imagens e os 3 testes da base correm na CI e passam. |
| Testes | 🟡 | Os 259 testes do código Rust e os 3 da base passam num computador. Usam apenas dados criados pelos próprios testes; nenhum foi executado com um corpus real. Incluem um conjunto de referência simulado cujas cópias falham de propósito (um bit alterado, um ficheiro em falta, um ficheiro a mais, uma pasta no lugar de um ficheiro) e uma ferramenta simulada que piora, perde casos ou devolve resultados cortados. Um teste percorre todos os comandos de corpus sobre um corpus sintético feito a partir de uma semente; não é lido nenhum ficheiro de um desenho real. |
| Hardware real | 🟠 | Não foi executado em nenhuma máquina nem placa: nada aqui foi experimentado em hardware. |
| Função planeada | 🟠 | Escrito: manifestos de conjuntos de referência, verificação de cópias, resultados classificados, a comparação com ficheiros de referência e a barreira. Por escrever: os testes de invariantes e a redução de um projeto real, que espera pelos leitores da ferramenta de projeto. |
| Requisitos | 🟠 | Dos 57 requisitos, 50 estão implementados, 5 em protótipo e 2 planeados; nenhum está validado e tudo só correu com dados feitos pelos testes. |

## 🎯 Visão geral

* **O que existe:** uma biblioteca e uma linha de comandos, sem janela. Escrevem e verificam o manifesto `SHA256SUMS` de um conjunto de referência contra cópias redundantes, leem ficheiros de resultados em que toda a falha leva uma de três classes e comparam uma execução com uma base de partida: a taxa medida de cada nível não pode baixar. Os relatórios mostram apenas hashes, níveis, classes e contagens. O comando `oracle` compara, verificação a verificação, um ficheiro observado com um ficheiro de referência e escreve o ficheiro de resultados. Anonimiza também um caso (`anonymise`): cada palavra e número é substituído por um neutro, exceto as palavras de uma lista a manter, e com uma lista de nomes que não podem sair não imprime nada se algum ainda lá estiver; a redução de um caso que falha a um pequeno (depuração por delta) é o comando `reduce`, que pergunta a um programa que a pessoa indica. `observed` transforma os valores de um estudo do explorador de desenho num ficheiro de observados que o `oracle` lê.
* **Planeado:** os leitores da ferramenta de projeto que dizem se um caso ainda falha, os testes com nome para os invariantes do modelo de projeto e, quando se aplicar, um tipo de tarefa do servidor. Nada disto existe ainda.

## 🧩 Papel no EH3D

EH3D-VALIDATION-LAB faz parte da família PHOENIX da EH3D Fabrication Suite. O que fará, o que ainda não fará, os seus requisitos e as suas relações com outros repositórios estão escritos na pasta `docs/`.

## 🏛️ Arquitetura

<p align="center">
  <img src="images/architecture.svg" alt="Arquitetura de EH3D-VALIDATION-LAB: quem o usa, o que contém e de que depende" width="100%">
</p>

Como as partes deste repositório se encaixam: quem o usa, o que contém e de que depende. A imagem é desenhada a partir de `docs/architecture.json` e verificada com o código.

## 🚀 Início rápido

Precisa de Python 3.10 ou superior para as verificações e de uma cadeia de ferramentas Rust para o código. O repositório EH3D-COMMON tem de estar clonado ao lado deste: os crates partilhados são lidos de lá por caminho.

```bash
cargo build --release
cargo test
cargo run -- manifest <golden-folder>
cargo run -- observed <level> <study.json>
python -I tools/ci_validate.py
python -I tools/make_architecture.py --check
python -I tools/make_structure.py --check --readmes
python -I -m unittest discover -s tools -p "test_*.py"
```

## 🧪 Testes

O código tem 259 testes (`cargo test`) e a base tem 3 (`python -I -m unittest discover -s tools -p "test_*.py"`); todos passam num computador. A CI executa a verificação do repositório, a das imagens, os testes da base e, para o código Rust, a verificação do formato, o clippy com os avisos tratados como erros e os testes em Linux e Windows.

## 🏗️ Compilação e publicação

A versão vive no ficheiro `VERSION` e em `eh3d.project.json`, e cada versão tem a sua entrada em [CHANGELOG.md](CHANGELOG.md). `cargo build --release` compila a biblioteca e o programa `eh3d-validation-lab`; as versões são publicadas no GitHub.

## 📂 Estrutura do repositório

<p align="center">
  <img src="images/repository-structure.svg" alt="Estrutura do repositório EH3D-VALIDATION-LAB" width="100%">
</p>

<details>
<summary>Versão em texto da árvore</summary>

```text
EH3D-VALIDATION-LAB/
├── docs/
│   ├── architecture.json structure.json         os dados das duas imagens
│   ├── SCOPE.md REQUIREMENTS.md                 o âmbito e o registo de requisitos com o teste de cada um
│   ├── DEPENDENCIES.md THREAT_MODEL.md          relações com outros repositórios e modelo de ameaças
│   ├── DECISIONS.md STATUS.md                   decisões que se aplicam aqui e estado honesto
│   ├── NOT_YET.md RULES.md                      ideias para mais tarde e regras para escrever código
│   ├── SUITE_FLOW.md                            um projeto de exemplo através de cinco programas
│   └── adr/                                     os registos das decisões aceites
├── AGENTS.md                                    regras para quem altera o repositório
├── deny.toml                                    política de licenças e avisos das dependências
├── src/                                         a biblioteca e a linha de comandos
├── tests/                                       testes, entre eles requisitos e fluxo
├── config/                                      o ficheiro de definições (todo o valor ajustado)
├── Cargo.toml Cargo.lock                        o pacote Rust e as suas dependências fixadas
├── rust-toolchain.toml                          a toolchain de Rust fixada
├── tools/                                       a verificação do repositório, os seus testes e as ferramentas das imagens
├── images/                                      banner e as imagens de Arquitetura e Estrutura do repositório
├── .github/                                     fluxos de CI e do painel, modelos de issues e pull requests
├── eh3d.project.json                            manifesto: versão, papel, maturidade e comando de compilação
├── VERSION                                      a versão do repositório
├── CHANGELOG.md                                 o que mudou em cada versão
├── SECURITY.md SUPPORT.md                       como comunicar uma vulnerabilidade e onde perguntar
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   como contribuir, o código de conduta e a licença
```

</details>

## 🗺️ Roteiro e limites conhecidos

**Limites conhecidos hoje**

* Código inicial: só foi executado com dados criados pelos seus próprios testes, nunca com um corpus real nem com um conjunto de referência real.
* Verifica que as cópias têm os mesmos bytes; pô-las em suportes diferentes cabe ao proprietário.
* Os testes de invariantes não estão escritos, e o redutor de casos só correu com casos feitos pelos próprios testes.

**A seguir**

* Escrever os testes de invariantes quando forem aceites os contratos de que este projeto depende (ver `docs/DEPENDENCIES.md`).

## 🌍 Idiomas

O README e os textos existem em inglês, espanhol, francês, italiano, alemão, chinês, japonês e português europeu.

## 🔗 Projetos relacionados

* [EH3D-DOCS](https://github.com/JuanenRac/EH3D-DOCS): o mapa da suite, a sua arquitetura, as convenções e as verificações partilhadas
* Relações planeadas, ainda por construir ([EH3D-PHOENIX-PCB](https://github.com/JuanenRac/EH3D-PHOENIX-PCB), [EH3D-COMMON](https://github.com/JuanenRac/EH3D-COMMON), [EH3D-LAB-BRIDGE](https://github.com/JuanenRac/EH3D-LAB-BRIDGE)): ver [docs/DEPENDENCIES.md](docs/DEPENDENCIES.md)

## 📚 Documentação

* [As convenções da suite](https://github.com/JuanenRac/EH3D-DOCS/blob/main/docs/CONVENTIONS.md)
* [Registo de alterações](CHANGELOG.md)
* [Âmbito](docs/SCOPE.md): para que serve o programa, o que não fará e o que nunca decide.
* [Requisitos](docs/REQUIREMENTS.md): o registo das capacidades, o estado de cada uma e o teste que a mostra.
* [Estado](docs/STATUS.md): o que existe, o que falta e o que continua em aberto.
* [Ainda não](docs/NOT_YET.md): boas ideias que ficam fora desta versão.
* [Fluxo entre os programas](docs/SUITE_FLOW.md): um projeto de exemplo através de cinco programas da suite, passo a passo.
* [Regras para alterar o repositório](AGENTS.md): as regras para quem altera o repositório.

## 🤝 Contribuir e comunidade

* Antes de um pull request, execute `python -I tools/ci_validate.py` e os testes da base: tudo tem de passar. Consulte [CONTRIBUTING.md](CONTRIBUTING.md) e o [código de conduta](CODE_OF_CONDUCT.md).
* O README existe em oito idiomas: uma alteração ao texto faz-se nos oito ficheiros, e as duas imagens são desenhadas a partir de `docs/architecture.json` e `docs/structure.json` com `tools/make_architecture.py` e `tools/make_structure.py`.
* Comunique uma vulnerabilidade em privado: [SECURITY.md](SECURITY.md). Perguntas, ideias e relatórios: electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTOR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENÇA

Software: GPL-3.0-or-later. Ver [LICENSE](LICENSE). Os projetos de hardware da suite usam a CERN OHL-S.
