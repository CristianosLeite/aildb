# Inversor de frequência da esteira de saída

Motor de 7,5 kW da esteira de saída do forno, acionado por inversor.

## Falha F0021

O inversor desarmava com a falha F0021, sobrecorrente na aceleração,
sempre que a esteira partia carregada depois de uma parada longa.

## Causa

A rampa de aceleração estava ajustada em 2 segundos, tempo curto para
tirar a carga da inércia. A corrente de partida passava do limite do
inversor antes de o motor ganhar velocidade.

## Correção

A rampa de aceleração foi aumentada para 8 segundos e a de
desaceleração para 6 segundos. Com o novo ajuste a esteira parte
carregada sem desarmar, e a corrente máxima medida ficou em 14 A.

## Observação

Se a falha voltar com a rampa longa, verificar o redutor e os
rolamentos da esteira, que podem estar travando.
