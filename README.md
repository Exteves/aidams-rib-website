# AIdam’s Rib

Vitrine em português do [projeto de genealogia](https://github.com/Exteves/aidamsrib). Abra [public/index.html](public/index.html) diretamente no navegador. Não há compilação, backend, coleta de dados ou dependências externas em tempo de execução.

A identidade, os estilos base e as cartas fictícias vêm do projeto original. As licenças do projeto e da Source Sans 3 estão em [public/assets](public/assets). Nunca copie árvores privadas para a pasta pública.

## Integração e publicação contínuas

O [fluxo Cloudflare](https://github.com/Exteves/aidams-rib-website/actions/workflows/cloudflare.yml) roda em pull requests e em cada push para `main`. Com Node.js 24, execute `npm ci --ignore-scripts` e `npm test` para reproduzir as verificações localmente. Elas validam referências da página, JavaScript, configuração de produção, regras de acesso e empacotamento.

Depois das verificações, apenas a versão atual de `main` pode ir para produção. As publicações são sequenciais. Para repetir uma publicação, use **Actions → Cloudflare → Run workflow** na branch `main`. Para desfazer uma alteração, reverta o commit em `main`. O mesmo fluxo publica a reversão.

Guarde o token em **Settings → Secrets and variables → Actions → CLOUDFLARE_API_TOKEN**. Restrinja Workers Scripts (Edit) à conta do site e Workers Routes (Edit), Zone (Read) e Zone WAF (Read) à zona `aidamsrib.com`. Renove o segredo antes do vencimento. O fluxo obtém o identificador da conta pela zona e interrompe a publicação se não conseguir confirmar a regra de bloqueio. A instalação inicial da regra exige um token separado com Zone WAF (Edit).

## Configuração inicial da Cloudflare Free

Apenas o conteúdo de `public/` vai para Workers Static Assets. A configuração desativa tanto workers.dev quanto as URLs de prévia. O bloqueio por país é uma regra do WAF da zona, independente do navegador. Ele usa o IP de saída da conexão, inclusive de VPNs e proxies. Robôs estrangeiros também são bloqueados, o que pode limitar a indexação.

1. Adicione `aidamsrib.com` ao plano Free da Cloudflare. Confira os registros importados com a zona original, incluindo MX, TXT e subdomínios. Se houver DNSSEC, siga o [procedimento de migração](https://developers.cloudflare.com/dns/zone-setups/full-setup/setup/) antes de trocar os servidores.
2. Na GoDaddy, mantenha o registro do domínio e substitua os servidores de nomes pelos dois atribuídos pela Cloudflare. Aguarde a zona ficar ativa. Verifique se há registros de estacionamento que conflitam com os [domínios personalizados](https://developers.cloudflare.com/workers/configuration/routing/custom-domains/) na raiz e em www. Remova apenas os registros de estacionamento confirmados. Preserve os serviços existentes.
3. Após instalar as dependências, disponibilize `CLOUDFLARE_API_TOKEN` na sessão por um gerenciador de segredos. Restrinja o token à conta e à zona corretas. São necessárias leitura da zona, edição de WAF da zona, Workers Scripts e Workers Routes. Não salve o token no repositório.
4. Execute os comandos abaixo na raiz do projeto. O primeiro instala a [regra personalizada](https://developers.cloudflare.com/waf/custom-rules/create-api/) em primeiro lugar, preservando as demais. Se uma regra com o mesmo nome já existir e estiver incorreta ou fora de ordem, corrija-a no painel antes de continuar.

```sh
node cloudflare.mjs install
node cloudflare.mjs check
node cloudflare.mjs deploy
```

O último comando permite uma publicação manual de contingência. Ele verifica a regra novamente antes de chamar Wrangler. A publicação direta com Wrangler ignora essa verificação.

```text
(http.host in {"aidamsrib.com" "www.aidamsrib.com"} and ip.src.country ne "BR")
```

A ação é Block. Confira se não há exceções de IP que ignorem as regras personalizadas. Ative HTTPS obrigatório e reative DNSSEC após a migração, se aplicável.

## Verificação

- `node --test cloudflare.test.mjs` testa instalação e falhas de configuração com respostas simuladas.
- `npm exec -- wrangler deploy --dry-run` valida o pacote sem publicar.
- Depois da publicação, teste os dois domínios em conexões com IP brasileiro e estrangeiro. Confira a página e um arquivo como `/assets/seamstress.svg`. Espere HTTP 200 no Brasil e 403 fora do país. Confirme o bloqueio em Eventos de segurança. Alterar cabeçalhos HTTP não simula outro país.
