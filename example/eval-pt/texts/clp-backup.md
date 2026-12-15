# Cópia de segurança dos programas de CLP

## Quando

Toda sexta-feira, no fim do segundo turno, o técnico de automação
copia o programa de cada CLP da fábrica. Uma cópia extra é feita
antes e depois de qualquer alteração de lógica.

## Onde fica

Os arquivos vão para a pasta `automacao/backup-clp` do servidor de
arquivos, em uma subpasta por máquina, com a data no nome. Uma
segunda cópia fica em um disco externo guardado no cofre da
manutenção.

## Quanto tempo

São mantidas as doze últimas cópias semanais de cada máquina e todas
as cópias feitas antes de uma alteração.

## Restauração

Para restaurar, o técnico carrega o arquivo mais recente no CLP com a
máquina parada e bloqueada, e confere a versão exibida na IHM com a
anotada no registro de alterações.
