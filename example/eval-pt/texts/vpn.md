# Acesso remoto por VPN

## Ocorrência

Na segunda-feira nenhum funcionário em trabalho remoto conseguiu
conectar a VPN. O cliente mostrava a mensagem "falha na negociação
segura" logo após a senha.

## Causa

O certificado do servidor de VPN havia expirado no domingo. Ele tinha
validade de um ano e não constava no calendário de renovações.

## Solução

Um novo certificado foi emitido pela autoridade certificadora interna
e instalado no servidor, e o serviço foi reiniciado. As conexões
voltaram sem alteração nos computadores dos usuários.

## Prevenção

A data de validade dos certificados passou a ser monitorada: o
sistema de monitoramento avisa a equipe 30 dias antes do vencimento.
