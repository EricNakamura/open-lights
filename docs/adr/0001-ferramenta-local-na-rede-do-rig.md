# Ferramenta local em cada local, na rede do rig

O uso é multi-local — vários lugares, cada um com seu rig Art-Net independente — e a ferramenta será usada por outros técnicos. Decidimos que o Open Lights é um app local (portátil, sem infraestrutura de servidor) que roda na mesma LAN dos equipamentos, com o engine dentro do app: quem emite Art-Net precisa alcançar a rede do rig, e Art-Net é broadcast UDP que não atravessa VPN/roteamento de forma confiável. Não há servidor central, hospedagem em VPN nem estado compartilhado entre locais; projetos (`.qxw`) viajam por arquivo. Acesso remoto, se um dia existir, será UI remota falando com o engine local — nunca Art-Net sobre VPN.

**Considered Options**: engine num Docker na VPN com UI no navegador — descartado: infra extra, ponto central de falha, roteamento frágil de Art-Net, e inacessível para terceiros que não têm a VPN.

**Status**: accepted
