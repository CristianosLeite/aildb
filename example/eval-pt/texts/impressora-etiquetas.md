# Impressora de etiquetas da expedição

Equipamento: impressora térmica Zebra ZT411, patrimônio 004512, na
bancada 3 da expedição.

## Ocorrência de 12 de março

A impressora parou de receber os trabalhos enviados pelo sistema de
expedição. O painel mostrava o equipamento pronto, sem erro de fita
nem de papel, mas a fila do servidor de impressão acumulava etiquetas.

O teste de ping para o endereço antigo, 10.20.4.37, respondia de outro
equipamento: um coletor novo havia recebido o mesmo endereço do
servidor DHCP. Havia um conflito de endereços na rede.

## Solução

Foi atribuído à impressora o endereço fixo 10.20.4.90, fora da faixa
distribuída pelo DHCP, e a porta do servidor de impressão foi
alterada para o novo endereço. A impressão voltou ao normal logo em
seguida, e as etiquetas acumuladas saíram na ordem.

## Prevenção

Todo equipamento fixo da expedição deve ter endereço reservado e
registrado na planilha de rede antes de ser ligado.
