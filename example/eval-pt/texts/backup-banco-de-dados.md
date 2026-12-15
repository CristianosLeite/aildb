# Cópia de segurança do banco de dados do ERP

## Rotina

Todas as noites, à 1h30, o servidor faz a cópia completa do banco de
dados do ERP. De hora em hora, durante o expediente, é copiado o
registro de transações.

## Retenção

As cópias diárias são mantidas por 30 dias e a do último dia de cada
mês por cinco anos. As cópias ficam no servidor de arquivos e são
replicadas para o armazenamento externo às 4h.

## Teste de restauração

No primeiro sábado de cada trimestre a cópia mais recente é
restaurada em um servidor de teste, e o financeiro confere os saldos
de três contas escolhidas ao acaso.

## Falha

Se a cópia noturna falhar, o agendador registra o erro e envia uma
mensagem para a equipe de TI, que deve repetir a cópia antes das 7h.
