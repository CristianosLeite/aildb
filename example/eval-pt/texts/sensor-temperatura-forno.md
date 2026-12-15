# Sensor de temperatura do forno de cura

Malha de controle TIC-204, com sensor PT-100 na zona 2 do forno.

## Sintoma

A temperatura indicada oscilava cerca de 15 °C sem que o forno
mudasse de regime, e as peças saíam com a cura irregular.

## Diagnóstico

O sensor foi medido com um calibrador e respondia corretamente. O
defeito estava no transmissor de temperatura, que convertia a
resistência do sensor em sinal de 4 a 20 mA: a saída variava mesmo
com uma resistência fixa na entrada.

## Solução

O transmissor foi substituído por um novo, configurado para a faixa
de 0 a 300 °C. A indicação ficou estável, e a malha foi sintonizada
de novo.

## Lembrete

A zona 2 trabalha a 180 °C. Um desvio maior que 5 °C por mais de dez
minutos gera o alarme de temperatura do forno.
