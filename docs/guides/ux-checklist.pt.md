# Checklist manual de UX (PC, DAW e app standalone)

Só o que não deu para automatizar. Marque OK ou anote o que viu (com captura de tela). Tempo de decodificar um piano grande: alguns segundos.

## Preparação

- [ ] Instalar a versão a testar (app, VST3 e CLAP). O Ableton Live usa VST3; Reaper e Bitwig aceitam VST3 e CLAP.
- [ ] Ter o arquivo de OS oficial e um backup `.ns4b`. Opcional: `ns4 library set "<backup>.ns4b"` para o plugin.

## App standalone

- [ ] No primeiro início, "Select File..." e "Select .ns4b..." abrem o seletor do Windows e o app não trava enquanto ele está aberto.
- [ ] Arrastar o `.exe` do OS, um `.ns4b` e um `.ns4p` para a janela: aparece a indicação ao passar o arquivo e o carregamento dá retorno.
- [ ] Som: tocar órgão, piano e synth; sem estalos ao girar knobs ou trocar de programa.
- [ ] Trocar a saída de áudio e o tamanho do buffer em Settings > Audio; fechar e abrir: a escolha foi mantida.
- [ ] Desconectar a interface de áudio com o app aberto: aparece algum aviso? Reconectar e "Rescan" traz o som de volta.
- [ ] Teclado MIDI: notas, velocity, pedal de sustain, pitch stick, mod wheel, aftertouch. A tela acompanha?
- [ ] Ligar o teclado MIDI depois do app aberto: "Rescan" encontra.
- [ ] Panic (`!`) solta todas as notas presas.
- [ ] Teclado do computador: `A S D F...` toca, `Z`/`X` oitava, `Espaço` sustain; Ctrl+K, Ctrl+S, Ctrl + / - / 0.
- [ ] Piano desligado num programa: ligar a camada e conferir se o som é o do programa (achado 1 do relatório).
- [ ] Windows com escala 125 %, 150 % e 200 %: texto nítido, nada cortado, cliques no lugar certo. Mover entre dois monitores.

## Plugin (repetir em cada DAW disponível: Ableton Live, Reaper, Bitwig)

- [ ] Inserir numa trilha MIDI: a janela abre inteira, nítida, no tamanho certo; fechar e reabrir várias vezes.
- [ ] Redimensionar a janela e usar o tamanho de texto do editor.
- [ ] Tocar pelo MIDI da trilha e clicando no teclado da tela.
- [ ] Mexer em 10 knobs e botões variados (órgão, piano, synth, efeitos): o som muda em todos? Anote os que não fazem nada.
- [ ] Gravar automação de um knob e reproduzir: o knob na tela acompanha.
- [ ] Parâmetro `Program`: trocar pelo DAW muda nome, controles e som.
- [ ] Salvar o projeto, fechar o DAW e reabrir: som e tela iguais aos salvos.
- [ ] Duas instâncias ao mesmo tempo: uma não altera a outra.
- [ ] Barra de espaço com o editor em foco: o transporte do DAW responde? Ctrl+S salva o projeto (e não abre o Save do plugin).
- [ ] Mudar buffer e sample rate do DAW; fazer um bounce offline e ouvir.
- [ ] Máquina sem `.ns4b` configurado: o editor explica como carregar sons?
