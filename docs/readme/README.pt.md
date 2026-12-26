<!-- Made by `cargo run -p dardo-readme`. The words are in docs/readme/texts, one file for each language, and what stands where is in docs/readme/page.md. -->

<p align="center"><a href="../../README.md">English</a> &nbsp; <a href="../../docs/readme/README.es.md">Español</a> &nbsp; <a href="../../docs/readme/README.fr.md">Français</a> &nbsp; <a href="../../docs/readme/README.de.md">Deutsch</a> &nbsp; <a href="../../docs/readme/README.it.md">Italiano</a> &nbsp; <b>Português</b> &nbsp; <a href="../../docs/readme/README.ja.md">日本語</a> &nbsp; <a href="../../docs/readme/README.ko.md">한국어</a> &nbsp; <a href="../../docs/readme/README.zh.md">简体中文</a></p>

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/pt/logo-dark.webp"><img src="../../assets/readme/pt/logo-light.webp" alt="Dardo" width="256"></picture></p>

<h1 align="center">Como usar o seu Mac<br>com as duas mãos na caneca de café</h1>

<p align="center">Diga ao seu Mac o que fazer. Ele olha a tela, clica, digita e confere se deu certo.</p>

<p align="center">
  <a href="../../docs/REFERENCE.md#development"><img src="https://img.shields.io/badge/tests-4%2C400%2B%20passing-2ea44f" alt="Mais de 4.400 testes, todos passando"></a>
  <a href="https://github.com/manurueda/dardo/releases/latest"><img src="https://img.shields.io/github/v/release/manurueda/dardo?label=version&color=3f6bff" alt="A versão mais recente"></a>
  <a href="https://github.com/manurueda/dardo/stargazers"><img src="https://img.shields.io/github/stars/manurueda/dardo?style=flat&color=3f6bff" alt="Estrelas"></a>
  <a href="#install"><img src="https://img.shields.io/badge/macOS-14%2B%2C%20Apple%20silicon-555" alt="Para macOS 14 ou posterior, com Apple Silicon"></a>
  <a href="#install"><img src="https://img.shields.io/badge/notarized-by%20Apple-555" alt="Autenticado pela Apple"></a>
  <a href="../../ARCHITECTURE.md"><img src="https://img.shields.io/badge/written%20in-Rust-555" alt="Escrito em Rust"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/github/license/manurueda/dardo?label=licence&color=555" alt="Licença MIT"></a>
  <a href="https://www.opensourcealternatives.to"><img src="https://www.opensourcealternatives.to/badge-osa.svg" alt="As seen on Open Source Alternatives" height="20"></a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="../../assets/list-dark.png">
    <source media="(prefers-reduced-motion: reduce)" srcset="../../assets/list-light.png">
    <source media="(prefers-color-scheme: dark)" srcset="../../assets/list-dark.webp">
    <img src="../../assets/list-light.webp" alt="O Dardo faz quatro coisas pedidas de um fôlego só. Elas ficam em uma lista no canto superior direito da tela, e o que já está feito aparece riscado" width="830">
  </picture>
  <br><sub>Isto é um desenho. O vídeo, sem cortes e com relógio, vem em seguida.</sub>
</p>

O Dardo é um agente de código aberto para o seu computador, e você fala com ele. Ele ouve você com um modelo de voz no seu próprio Mac e pensa com o plano do Claude ou do ChatGPT que você já tem, ou com um modelo seu.

O Dardo começou como o [Freefall, de Walid Boulanouar](https://github.com/walidboulanouar/freefall), e é uma reescrita independente dele em Rust: um programa só, de 44 MB, no lugar de um app em Swift com um programa em Python ao lado. [O que é diferente](../../DIFFERENCES.md) (em inglês).

<p align="center"><b><a href="https://github.com/manurueda/dardo/releases/latest/download/Dardo-for-Mac.zip">Baixar para Mac</a></b>, ou <a href="#let-claude-install-it">deixe o Claude instalar para você</a>.</p>

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/pt/how-dark.webp"><img src="../../assets/readme/pt/how-light.webp" alt="Você fala, ele olha e faz" width="830"></picture></p>

## O que você pode dizer

<table>
<tr><th></th><th align="left">Você diz</th><th align="left">Dardo</th></tr>
<tr><td rowspan="4">⚡ <b>Na hora</b></td><td>“Abre o Notas”</td><td>Abre o Notas</td></tr>
<tr><td>“Rola para baixo”</td><td>Move a página</td></tr>
<tr><td>“Próxima aba”</td><td>Vai para a próxima aba</td></tr>
<tr><td>“Aperta Salvar”</td><td>Aperta o botão com esse nome</td></tr>
<tr><td rowspan="2">✍️ <b>Escrever</b></td><td>“Escreve que vou me atrasar e manda”</td><td>Digita onde você estiver e envia</td></tr>
<tr><td>“Diz para a Ana que quinta às duas dá certo”</td><td>Acha o e-mail dela e responde</td></tr>
<tr><td rowspan="2">🔎 <b>Achar</b></td><td>“Quando é o almoço com a Marta?”</td><td>Olha no seu calendário e conta para você</td></tr>
<tr><td>“Mostra onde fica o relógio”</td><td>Aponta para ele e não clica em nada</td></tr>
<tr><td rowspan="2">📋 <b>Tarefas longas</b></td><td>“Procura um trem, põe no meu calendário e avisa a Marta”</td><td>Faz uma coisa depois da outra e vai riscando da lista</td></tr>
<tr><td>“Faz o que está escrito nesta página”</td><td>Lê todos os passos primeiro e risca cada um depois de ver que deu certo</td></tr>
<tr><td rowspan="2">⏳ <b>Vigiar</b></td><td>“Tell me when the second tab is done”</td><td>Fica de olho nessa aba do seu terminal e diz quando o Claude Code ou o Codex terminou ou pergunta algo. Por enquanto, em inglês ou espanhol</td></tr>
<tr><td>“When it finishes, tell it to run the tests”</td><td>Escreve isso lá uma vez e envia</td></tr>
<tr><td rowspan="2">📌 <b>Guardar</b></td><td>“Põe leite na minha lista”</td><td>Anota. A sua lista fica pequena em um canto da tela</td></tr>
<tr><td>“Lembra que eu uso o Safari”</td><td>Daí em diante, leva isso em conta</td></tr>
<tr><td>💳 <b>Pagar</b></td><td>“Paga a conta de água”</td><td>Vai até lá, diz quanto custa e espera o seu “sim, confirma o pagamento”</td></tr>
<tr><td rowspan="2">✋ <b>Parar</b></td><td>“Cancela”</td><td>Ele para</td></tr>
<tr><td>Esc, duas vezes</td><td>Interrompe tudo, em menos de 50 milissegundos</td></tr>
</table>

Ele entende 14 idiomas. “Abre o Notas”, “rola para baixo” e “aperta Salvar” funcionam na hora em todos eles. [Tudo o que ele entende](../../docs/REFERENCE.md#what-you-can-say) (em inglês).

Olá, você que tem um Mac:

Dois dias. Foi quanto duraram os meus créditos quando usei o Skydive.

O Dardo não tem créditos. E você pode ler cada linha dele antes de deixar que ele chegue perto do seu mouse.

É isto que você leva.

<div align="center">

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/pt/list-dark.webp"><img src="../../assets/readme/pt/list-light.webp" alt="Peça três coisas. Ele faz as três." width="830"></picture>

Elas aparecem em uma lista e vão sendo riscadas. Diga mais uma enquanto ele trabalha, e ela se junta às outras. Se você parar o Dardo, é só dizer “continua” que ele retoma de onde estava.

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/pt/write-dark.webp"><img src="../../assets/readme/pt/write-light.webp" alt="Você fala. Ele digita." width="410"></picture> <picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/pt/mouse-dark.webp"><img src="../../assets/readme/pt/mouse-light.webp" alt="Ele trabalha. O mouse é seu." width="410"></picture>

Em qualquer app, onde estiver o seu cursor. Depois diga “envia”.<br>Ligue **Trabalhar atrás das minhas janelas** e continue o que estava fazendo.

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/pt/cancel-dark.webp"><img src="../../assets/readme/pt/cancel-light.webp" alt="Três segundos para mudar de ideia." width="830"></picture>

Antes de enviar, apagar ou fechar algo que você não pediu, ele avisa. “Cancela” basta. Nos ajustes você escolhe: de um a dez segundos, uma pergunta toda vez ou nenhuma espera.

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/pt/pay-dark.webp"><img src="../../assets/readme/pt/pay-light.webp" alt="Ele nunca gasta um centavo que você não mencionou." width="830"></picture>

Ele diz quanto custa e quem recebe, e espera. Só “sim, confirma o pagamento” paga, porque um “sim” sozinho pode ser para outra pessoa na sala. Acha que é pergunta demais? Ligue **Pagar** nos ajustes e, depois de três segundos, ele compra o que você pediu. Se não souber se um pagamento foi concluído, ele pergunta antes de pagar de novo.

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/pt/word-dark.webp"><img src="../../assets/readme/pt/word-light.webp" alt="Uma palavra basta." width="410"></picture> <picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/pt/where-dark.webp"><img src="../../assets/readme/pt/where-light.webp" alt="Não está achando? Ele aponta." width="410"></picture>

Diga “quando eu disser e-mail, abre o meu e-mail”. Daí em diante, “e-mail” basta. Uma palavra também pode valer por cinco coisas seguidas.<br>Pergunte onde fica alguma coisa. Ele desenha um círculo em volta e não clica em nada.

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/pt/home-dark.webp"><img src="../../assets/readme/pt/home-light.webp" alt="Sua voz fica no seu Mac." width="830"></picture>

Um modelo no seu Mac transforma a voz em texto. O Claude recebe as palavras e, quando precisa, uma imagem da tela. Nela, os campos de senha, cartão e código ficam pretos no app que está na frente.

### O resto cabe em um painel pequeno

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/box-dark.png"><img src="../../assets/box-light.png" alt="O painel dele: como ele está, com as teclas e o interruptor que desligam o microfone, o que foi pedido por último, o interruptor para trabalhar atrás das janelas, os tokens de hoje, Settings e Quit" width="460"></picture>

Clique na seta da barra de menus. Você vê o que pediu por último, o que deu errado e quanto ele usou hoje. O interruptor no alto desliga o microfone dele, e Control duas vezes também. O que ele está fazendo continua.

<picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/pt/window-dark.webp"><img src="../../assets/readme/pt/window-light.webp" alt="A janela dele, aberta no que você pode dizer: à esquerda uma lista de páginas, e à direita as frases, com o que cada uma faz e um botão para testar" width="830"></picture>

Para abrir esta janela, clique em **Ajustes** no painel. Ali está o que você pode dizer, e muitas das frases têm um botão para testar. Também estão lá as suas palavras, os seus atalhos, o que cada versão nova trouxe e tudo o que você pediu, passo a passo.

</div>

<a id="compare"></a>

## Dardo, Skydive e os outros

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/pt/hours-dark.webp"><img src="../../assets/readme/pt/hours-light.webp" alt="Quantas horas por semana cada um pode ouvir você. Dardo: todas as 168. Skydive: 25 com o plano de 500 dólares por mês, 10 com o de 200 e 5 com o de 100" width="830"></picture></p>

<table>
<tr><th></th><th>Dardo</th><th>Skydive</th><th>Freefall</th><th>Opensky</th><th>DeskDive</th></tr>
<tr><td>💸 Grátis</td><td align="center">✅</td><td align="center">❌<br>$100+</td><td align="center">✅</td><td align="center">✅</td><td align="center">✅</td></tr>
<tr><td>🧠 Pensa com um plano que talvez você já tenha</td><td align="center">✅<br>Claude</td><td align="center">✅<br>ChatGPT Pro</td><td align="center">✅<br>ChatGPT</td><td align="center">✅<br>ChatGPT</td><td align="center">✅<br>Claude, ChatGPT</td></tr>
<tr><td>🎙️ A sua voz fica no seu computador</td><td align="center">✅</td><td align="center">❌</td><td align="center">🟡</td><td align="center">✅</td><td align="center">🟡</td></tr>
<tr><td>👐 Nenhuma tecla para segurar</td><td align="center">✅</td><td align="center">✅</td><td align="center">🟡</td><td align="center">🟡</td><td align="center">🟡</td></tr>
<tr><td>🖱️ O mouse continua seu enquanto ele trabalha</td><td align="center">✅</td><td align="center">🟡</td><td align="center">✅</td><td align="center">✅</td><td align="center">❌</td></tr>
<tr><td>🖼️ Envia imagens, não um vídeo ao vivo</td><td align="center">✅</td><td align="center">❌</td><td align="center">🟡</td><td align="center">✅</td><td align="center">✅</td></tr>
<tr><td>🍎 Verificado pela Apple</td><td align="center">✅</td><td align="center">✅</td><td align="center">❌</td><td align="center">✅</td><td align="center">❌</td></tr>
<tr><td>🔓 O código é aberto</td><td align="center">✅</td><td align="center">❌</td><td align="center">✅</td><td align="center">✅</td><td align="center">✅</td></tr>
<tr><td>🇪🇺 Funciona na Europa</td><td align="center">✅</td><td align="center">🟡</td><td align="center">✅</td><td align="center">✅</td><td align="center">✅</td></tr>
<tr><td>⌨️ Você também pode escrever para ele</td><td align="center">❌</td><td align="center">✅</td><td align="center">✅</td><td align="center">✅</td><td align="center">✅</td></tr>
<tr><td>🪟 Windows</td><td align="center">🟡</td><td align="center">✅</td><td align="center">🟡</td><td align="center">✅</td><td align="center">✅</td></tr>
<tr><td>🎮 Jogos e vídeos</td><td align="center">❌</td><td align="center">✅</td><td align="center">🟡</td><td align="center">🟡</td><td align="center">🟡</td></tr>
</table>

✅ sim &nbsp; 🟡 em parte, ou se você configurar &nbsp; ❌ não

**Fique com o Skydive** se você quer algo para jogos e vídeos.

**Fique com o Dardo** se você quer falar com o seu Mac o dia todo sem ficar de olho em um contador, ou se a sua voz deve ficar em casa.

<sub>O que você pede ao Dardo conta para os limites do seu plano do Claude. Ouvir não conta. Os dados são das páginas de cada projeto, como estavam em 24 de dezembro de 2026: <a href="https://openai.com/index/meet-skydive/">Skydive</a> e <a href="https://help.openai.com/en/articles/20001745-using-skydive-on-your-mac">a ajuda dele</a>, <a href="https://github.com/walidboulanouar/freefall">Freefall</a> 0.3.1, <a href="https://github.com/saadkamal/opensky">Opensky</a> 0.9.12 e <a href="https://github.com/lymvista/DeskDive">DeskDive</a> 0.4.2.</sub>

## O que tem dentro

| | |
|---|---|
| 🎙️ **Ouve** | Cohere Transcribe Nano, no seu Mac. Uma frase leva 58 ms |
| 🧠 **Pensa** | Claude Sonnet 5.6, pelo seu próprio Claude Code. Ele escreve o caminho inteiro de uma vez, uma linha para cada passo |
| 👀 **Vê** | Uma imagem da tela, e o que o macOS diz que há nela |
| 🖱️ **Age** | Cliques de verdade e teclas de verdade. Um clique leva 2 ms |
| 🔁 **Confere** | Um passo só conta como feito quando o app mostra: o texto está no campo, a aba sumiu |
| 🦀 **É** | Um programa só, em Rust, de 44 MB. Sem servidor, sem conta, sem porta aberta |

[ARCHITECTURE.md](../../ARCHITECTURE.md) (em inglês) acompanha um pedido por tudo isso, milissegundo a milissegundo.

## Ele é rápido?

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/pt/speed-dark.webp"><img src="../../assets/readme/pt/speed-light.webp" alt="O Dardo ao lado do código em Python com que ele começou. Primeira ação de uma tarefa escrita: 0,97 s, antes 1,32 s. Primeira ação de uma tarefa falada: 1,9 s, antes 1,8 s, então aí o Dardo é mais lento. Tarefas faladas que deram certo: 27 de 30, antes 25 de 30. Perguntas feitas nas 24 tarefas escritas: 8, antes 28. Começa a ouvir: 22 ms, antes 119 ms. Memória com o modelo de voz: 597 MB, antes 648 MB" width="830"></picture></p>

“Abre o Notas”, “rola para baixo” e outras coisas pequenas não precisam do Claude. Acontecem menos de meio segundo depois da sua última palavra. Para todo o resto o Claude tem que pensar, e é isso que a imagem mostra.

As barras cinza são o código em Python do Freefall com que o Dardo começou, com o mesmo Claude e as mesmas tarefas. [BENCHMARKS.md](../../BENCHMARKS.md) (em inglês) conta como foi medido, e o que não foi.

### E em um trabalho inteiro?

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/pt/jobs-dark.webp"><img src="../../assets/readme/pt/jobs-light.webp" alt="Quanto tempo demoram trabalhos inteiros, da última palavra até o Dardo dizer que está feito. Rola para baixo: 0,4 segundo. Avisa a Ana que vou atrasar dez minutos: 1,5. Onde eu mudo o meu endereço aqui: 1,5. Põe no carrinho o mais barato que chega amanhã: 1,7. Resolve este sudoku: 9,3. Põe no meu calendário a reunião que a Laura menciona: 11,5. Compra o café descafeinado mais barato, um pacote, e paga: 12,1. Escreve para os quatro criadores daqui que falam de IA: 14,6" width="830"></picture></p>

Da sua última palavra até ele dizer que está feito. Ele pagou como paga com **Pagar** ligado: os três segundos em que você ainda pode dizer “cancela” estão aí dentro. As quatro mensagens também, cada uma sobre o que aquela pessoa tinha publicado. Quem falou foi uma voz de computador, em inglês, e as páginas eram nossas, então ninguém recebeu mensagem e nada foi pago.

### E ao lado de outro?

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="../../assets/readme/pt/race-dark.webp"><img src="../../assets/readme/pt/race-light.webp" alt="O Dardo e o Glide com os mesmos 14 pequenos comandos no mesmo Mac, três vezes cada um. Deram certo: Dardo 42 de 42, Glide 20 de 42. Em uma janela do Mac, o Glide é mais rápido no que sabe fazer, 0,03 segundo para um clique em que o Dardo leva 0,3. Em uma página da web, só rolar e digitar deram certo todas as vezes com o Glide" width="830"></picture></p>

O [Glide](https://github.com/wrong-nebula/glide) é outro agente aberto para o Mac. Os dois receberam os mesmos 14 pequenos comandos no mesmo Mac, três vezes cada um. Um ponto cheio é uma tentativa que deu certo, e o número é quanto ela demorou.

Onde o Glide não precisa de um modelo, ele é mais rápido que o Dardo: 0,03 segundo para um clique, e o Dardo leva 0,3. O que precisa de um vai para o modelo pequeno do Mac, e esse se perdeu na maioria das vezes. No Chrome, dois dos três cliques dele em um botão nunca chegaram, e ele disse que tinha apertado. O Dardo olha a página para ver se deu certo.

Os dois receberam os comandos por escrito, em inglês, então o tempo de ouvir não está aí. O Glide rodou do jeito que vem. Também dá para usar um modelo maior nele, e isso nós ainda não medimos. Quem mediu fomos nós, em 24 de dezembro de 2026, e [BENCHMARKS.md](../../BENCHMARKS.md) (em inglês) conta como.

## Agora, as más notícias

**Ele erra, e erra com o seu mouse.** No nosso próprio teste ele acertou 27 de 30 tarefas faladas. As outras três, não.

**Ele precisa de um plano pago do Claude.** O que você pede conta para os limites desse plano. [Outros modelos](#models) também funcionam, com menos do que você viu acima.

**Você só pode falar com ele.** Não há onde digitar.

## O que fazer agora

1. [Baixe o Dardo](https://github.com/manurueda/dardo/releases/latest/download/Dardo-for-Mac.zip) e arraste-o para a pasta Aplicativos.
2. Abra o Dardo e clique em **Permitir**. O macOS pergunta se ele pode ouvir você, clicar e digitar por você e ver a sua tela.
3. Espere chegarem os ouvidos dele, um modelo de voz de 481 MB. Depois diga “abre o Notas”.

Se você não gostar, clique em **Encerrar** no painel e arraste o Dardo para o Lixo. [Uma linha no Terminal](#remove-it) apaga o resto.

Manu

P.S.: Aprenda a frear antes de aprender qualquer outra coisa. Largue a caneca e aperte Esc duas vezes. Não importa o que o Dardo esteja fazendo, ele para em menos de 50 milissegundos. Ninguém deveria entregar o mouse sem saber disso.

---

<a id="install"></a>

## Instalar

Você precisa de um Mac com Apple Silicon, macOS 14 ou posterior e um plano pago do Claude: Pro ou superior.

- **Na primeira vez que você abre o Dardo,** o macOS diz que ele veio da internet e que a Apple não achou nada de ruim nele. Clique em **Abrir**.
- **Quando o macOS oferecer “Encerrar e Reabrir”,** aceite. O Dardo volta sozinho.
- **Ainda não tem o Claude Code?** A primeira página o baixa da Anthropic, e você entra na conta do seu plano pelo navegador.
- **No macOS 27.3 ou posterior,** quando ele pedir permissão para clicar e digitar, escolha a opção que em inglês se chama **Override System Protections**. Com **Choose Apps**, o que o Dardo digita pode se perder.

Daí em diante ele se atualiza sozinho. Se algo não funcionar, isto diz o que falta:

```sh
/Applications/Dardo.app/Contents/MacOS/Dardo doctor
```

<a id="let-claude-install-it"></a>

### Deixe o Claude instalar

Cole isto no Claude Code, ou em qualquer agente com um terminal no seu Mac:

```text
Install Dardo on this Mac. Follow the "Steps for an agent" in
https://raw.githubusercontent.com/manurueda/dardo/main/README.md
and tell me what only I can do.
```

<details>
<summary>O que o agente lê (em inglês)</summary>

#### Steps for an agent

Go through them in order, and stop where one fails.

1. **See that the Mac fits.** `uname -m` says `arm64`, and
   `sw_vers -productVersion` says 14 or later. If `/Applications/Dardo.app` is
   there already, go on with step 4: it keeps itself up to date.
2. **Get it, and check who signed it.** Go on only if the last line is
   `signed by its author, checked by Apple`.

   ```sh
   dir=$(mktemp -d)
   curl -fsSL -o "$dir/Dardo.zip" https://github.com/manurueda/dardo/releases/latest/download/Dardo-for-Mac.zip
   ditto -x -k "$dir/Dardo.zip" "$dir"
   codesign --verify --strict -R='identifier "io.github.manurueda.dardo" and anchor apple generic and certificate leaf[subject.OU] = E7DSAREY76 and notarized' "$dir/Dardo.app" && echo "signed by its author, checked by Apple"
   ```

3. **Put it in its place.** `mv "$dir/Dardo.app" /Applications/`
4. **See that Claude Code is there.** `claude auth status` says whether somebody
   is signed in. Without Claude Code, install it with
   `curl -fsSL https://claude.ai/install.sh | bash`. If nobody is signed in, ask the
   user to run `claude auth login`: only they can sign in, in their browser.
5. **Open it.** `open /Applications/Dardo.app`
6. **Tell the user what is theirs to do.** On the first page they click **Allow**,
   and say yes each time macOS asks: Microphone, Accessibility, and Screen &
   System Audio Recording. Since macOS 27.3 Accessibility is called System & App
   Protection Override, and there they choose **Override System Protections**. When
   macOS offers **Quit & Reopen**, they take it. Never try to give these permissions
   for them.
7. **Check it.** `/Applications/Dardo.app/Contents/MacOS/Dardo doctor` says
   what is ready and what is missing.

When it is ready, the user says "open Notes", and Notes opens.

</details>

<a id="remove-it"></a>

### Remover o Dardo

1. Se você ligou **Abrir no início da sessão** nos ajustes dele, desligue.
2. Clique em **Encerrar** no painel e arraste o Dardo da pasta Aplicativos para o Lixo.
3. O macOS ainda tem o nome dele em Ajustes do Sistema > Privacidade e Segurança, nas listas do microfone, de clicar e digitar e da tela. Tire o Dardo dali ou desligue-o.
4. Com a linha abaixo, apague o que ele guardou. Na primeira pasta estão os ajustes, a memória e o modelo de voz dele, na segunda o registro, se você guardou um, e na terceira o que você escreveu em `config.toml`.

```sh
rm -rf ~/Library/Application\ Support/Dardo ~/.dardo ~/.config/dardo
```

Se você adicionou o Dardo ao Claude Code, `claude mcp remove dardo --scope user` o tira de lá. O Claude Code fica, mesmo que tenha sido o Dardo quem o baixou para você. A Anthropic explica [como remover o Claude Code](https://code.claude.com/docs/en/setup#uninstall-claude-code).

<a id="models"></a>

## Modelos

Quem pensa é o Claude Code com o Sonnet 5.6, e o Cohere Transcribe Nano escreve o que você diz, no seu Mac. Só com o Claude você tem o Dardo inteiro. Com outro modelo você segura uma tecla enquanto fala, e um pedido longo não tem lista na tela.

<details>
<summary>Como usar outro modelo</summary>

Crie o arquivo `~/.config/dardo/config.toml`:

```toml
provider = "chatgpt:default"
live_provider = "off"
stt = "parakeet:ultra"
```

`provider` pensa. `live_provider` tem que ficar em `off` com qualquer modelo que não seja o Claude. `stt` escreve o que você diz, em 25 idiomas.

| Você tem | `provider` | Você precisa de |
|---|---|---|
| Um plano do Claude | `claude-code:claude-sonnet-5-6` | [Claude Code](https://code.claude.com), que o app baixa para você |
| Um plano do ChatGPT | `chatgpt:default` | [Codex CLI](https://github.com/openai/codex), com a sua conta conectada |
| Um modelo seu | `ollama:`, `lmstudio:`, `vllm:`, `openai-compatible:` | Um modelo que veja imagens |
| Uma chave de API | `openai:`, `anthropic:`, `gemini:`, `openrouter:`, `deepseek:`, `vercel:` | `dardo serve`, o cérebro sem o app. O app não aceita chaves |

Ouvir o tempo todo se chama **Live** no app. Com `off`, aperte Control duas vezes e segure a tecla enquanto fala.

Com um plano, o Dardo abre o `claude` ou o `codex` como você faria, e nunca lê o seu login. Confira se os termos do seu plano permitem isso.

Dos modelos abertos do Ollama, o Dardo prefere o `qwen3-vl:4b-instruct`. Ninguém mediu nenhum deles no Dardo ainda, então não há nenhum para recomendar.

</details>

<a id="questions"></a>

## Perguntas

**Ele é uma cópia do Skydive ou do Freefall?** Do Skydive, não: ele é [uma alternativa](#compare). Do Freefall ele tem o que faz, o jeito de desenhar e a maior parte das regras de segurança. O programa foi escrito de novo, em Rust. [DIFFERENCES.md](../../DIFFERENCES.md) (em inglês) conta o que é novo.

**Ele custa alguma coisa além do meu plano do Claude?** Não. Também não é preciso criar conta.

**Posso usar o meu plano do Claude assim?** O Dardo abre no seu Mac o programa `claude`, do jeito que a Anthropic o fez, e nunca vê o seu login. Quem diz onde um plano pode ser usado é a Anthropic, e [esta é a página dela](https://code.claude.com/docs/en/legal-and-compliance#authentication-and-credential-use).

**Ele é melhor do que o uso do computador no Claude Code?** Ele foi feito para você falar com ele, e também clica e digita em navegadores e terminais. Para arquivos e código, o Claude Code é melhor. Ninguém cronometrou um contra o outro.

**Posso escrever para ele?** No app, não. No Claude Code, sim: ligue **Deixar outros programas usarem o Dardo** nos ajustes e escreva “pede para o Dardo abrir o orçamento e me dizer o total”.

**Preciso segurar uma tecla enquanto falo?** Com o Claude, não: ele ouve até você desligar o microfone dele.

**Ele ouve todo mundo na sala?** Sim. Ele não distingue a sua voz de outra. Desligue o microfone dele quando outras pessoas estiverem falando: aperte Control duas vezes. Ele termina o que está fazendo, e se você voltar em até meia hora ele ainda sabe do que vocês estavam falando.

**Quais idiomas ele entende?** Quatorze: português, inglês, espanhol, francês, alemão, italiano, holandês, polonês, grego, árabe, vietnamita, chinês, japonês e coreano. Comandos curtos, “sim”, “não” e “pare” não precisam do Claude em nenhum deles. Eu falo inglês e espanhol com ele o dia todo. Nos outros doze, até agora ele só ouviu [vozes de computador](../../BENCHMARKS.md#short-orders-in-other-languages) (a página é em inglês), então me conte como ele se sai com a sua. As janelas dele existem em 50 idiomas. Elas aparecem no idioma do seu Mac, e nos ajustes você pode mudar isso.

**Ele se lembra de mim?** Do que você pedir: “lembra que o meu terminal é o Ghostty”. Com “o que você lembra de mim?” ele conta tudo, e “esquece tudo” apaga. Fica em um arquivo no seu Mac, e o Claude o lê junto com o que você diz. Isso não autoriza nada: para pagar, ele continua esperando você.

**Por que uma segunda seta segue o meu ponteiro?** É o Dardo. A luz dela mostra se ele está ouvindo você. Para escondê-la até ele ter algo a dizer, desligue **Mostrar a seta ao lado do meu mouse** nos ajustes.

**Existe para Windows ou Linux?** Existe uma primeira prévia para os dois, em um terminal: você digita, e ela ainda não tem voz. Até agora ninguém nos contou como ela se sai no próprio computador. [Você pode ser a primeira pessoa](../../docs/preview.md) (em inglês).

<a id="privacy"></a>

## Privacidade

O Dardo fala com estes três, e com mais ninguém:

- **Claude**, pelo seu próprio Claude Code: as suas palavras, quando já são texto, e imagens da sua tela. Ele pergunta antes de enviar a primeira imagem.
- **GitHub**, uma vez por hora e quando você abre o painel do Dardo: para ver se há uma versão mais nova.
- **Hugging Face**, uma vez: para o modelo de voz.

A sua voz fica no seu Mac. Não há estatísticas. No app que está na frente, os campos de senha, cartão e código ficam pretos nas imagens e nunca são lidos. [A referência](../../docs/REFERENCE.md#privacy-in-detail) (em inglês) conta tudo.

<a id="safety"></a>

## Segurança

Um texto na tela pode enganar o agente que o lê. Não deixe o Dardo sozinho com algo que você não gostaria que fosse feito.

- Ele faz o que você pede sem pedir confirmação.
- O que você não mencionou, ele anuncia, e espera três segundos. Diga “cancela”, clique nessa palavra ou aperte Esc.
- **O dinheiro** espera o seu “sim, confirma o pagamento”, pelo tempo que você precisar para achar o cartão.
- **Mensagens para três pessoas ou mais** esperam um único sim, que vale para todas, a não ser que você tenha dito o nome de cada uma. “Para o Theo não” vale a qualquer momento.
- **“Não sou um robô”** é você quem marca. O Dardo mostra a caixinha, espera por você e continua.
- Três interruptores dizem o que ele pode fazer sem perguntar: **Enviar mensagens** está ligado, **Pagar** e **Digitar senhas** estão desligados.
- Ele para quando você toca no mouse ou no teclado, a não ser que esteja trabalhando atrás das suas janelas.
- No fim ele olha a tela de novo. Se não consegue ver que deu certo, ele avisa.
- Ele nunca bloqueia o Mac, nunca encerra a sua sessão e nunca força um app a encerrar.

[O que espera pelo seu sim](../../docs/REFERENCE.md#what-waits-for-your-yes) está na referência, e [SECURITY.md](../../SECURITY.md) diz como avisar se você achar um jeito de driblar essas verificações (os dois em inglês).

<a id="write-to-me"></a>

## Escreva para mim

Ele fez algo de bom para você, ou alguma bobagem? Quero saber das duas coisas: **jm.glezderueda at gmail.com**

Se algo não funciona, uma [issue](https://github.com/manurueda/dardo/issues) é melhor. A próxima pessoa com o mesmo problema acha a resposta ali.

<a id="credits"></a>

## Agradecimentos

- [Walid Boulanouar](https://github.com/walidboulanouar/freefall) e todos os que mandaram mudanças para o Freefall. O que o Dardo faz, o jeito de desenhar, o protocolo e a maior parte das regras de segurança vêm de lá.
- [gjordj](https://github.com/gjordj) e [cristyansv](https://github.com/cristyansv), que testaram o Dardo em Macs que eu não tenho, acharam o que estava errado ali e consertaram.
- [Voice-control-agent](https://github.com/aievolutionpl/Voice-control-agent), de aievolutionpl (MIT), pelas teclas do Windows.
- Cohere (Apache 2.0), NVIDIA e Moondream (CC BY 4.0) pelos modelos de voz, e melser, istupakov e Olicorne por transformá-los em arquivos ONNX.
- [Geist](https://github.com/vercel/geist-font), da Vercel e do basement.studio (SIL Open Font License 1.1), pelas letras.

[MIT](../../LICENSE), como o original.

## P.P.S. para quem lê até o fim

Em 22 de dezembro ninguém tinha ouvido falar do Dardo. Esta linha é o que veio depois. O degrau grande é o dia no Hacker News.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../../assets/stars-dark.png">
    <img src="../../assets/stars-light.png" alt="As estrelas do Dardo no GitHub, hora a hora. A linha fica em zero por quase todo o dia 23 de dezembro, depois sobe depressa e está em 165 em 25 de dezembro" width="830">
  </picture>
</p>
