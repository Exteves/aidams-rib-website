# AIdam’s Rib

Vitrine em português do [projeto de genealogia](https://github.com/Exteves/aidamsrib). O site usa Yew para gerar HTML estático durante a compilação e WebAssembly para ativar o visualizador de cartas e a estimativa do baralho no navegador. Não há backend. O contato abre o aplicativo de e-mail do visitante.

A identidade, os estilos base e as cartas fictícias vêm do projeto original. As licenças do projeto e da Source Sans 3 estão em [public/assets](public/assets). Nunca copie árvores privadas para a pasta pública.

## Testes e publicação no Cloudflare Pages

Em Linux x86-64, use Node.js 24, Bash, um compilador C com os arquivos de desenvolvimento da libc, curl e tar. Execute `npm test` para compilar as duas versões do aplicativo e validar os arquivos. O script instala Rust pelo rustup caso necessário, adiciona o destino WebAssembly e verifica o SHA-256 do wasm-bindgen. Para outros sistemas, instale a versão do wasm-bindgen indicada em `build.sh` no PATH antes de compilar.

Para conferir o site localmente, rode `npm run build` e sirva `public/` por HTTP, por exemplo com `python3 -m http.server 8080 --directory public`. Abra http://localhost:8080. Edite os componentes em `src/` e os estilos em `public/`. O HTML e os arquivos em `public/pkg/` são gerados. O preço estimado e o endereço de atendimento ficam em `src/order.rs`.

O [GitHub Actions](https://github.com/Exteves/aidams-rib-website/actions/workflows/cloudflare.yml) executa os testes a cada push para `main`. Após os testes, o fluxo aciona um Deploy Hook do Cloudflare Pages vinculado a `main`. O Pages busca o código diretamente no GitHub. Configure o projeto com estes valores.

| Campo | Valor |
| --- | --- |
| Repositório | `Exteves/aidams-rib-website` |
| Branch de produção | `main` |
| Prévia de outras branches | Desativada |
| Diretório raiz | Raiz do repositório |
| Comando de build | `npm test` |
| Diretório de saída | `public` |
| Variável de build | `NODE_VERSION=24` |

O Pages repete os testes antes de publicar. Confira o resultado em **Workers & Pages → aidamsrib → Deployments**. O sucesso da etapa `deploy` no GitHub confirma o recebimento do pedido. Se os testes falharem, a versão anterior continua disponível. Para desfazer uma alteração, reverta o commit em `main`. Guarde o endereço do hook como segredo `PAGES_DEPLOY_HOOK` no GitHub Actions. Desative o disparo automático por push no Pages para evitar builds duplicados. Para testar a restrição geográfica, execute **Actions → Verify geographic access → Run workflow** a partir de `main`.

## Restrição de acesso por país

A restrição fica na Cloudflare. O código deste repositório público pode ser lido de qualquer país. Antes de publicar, confira as duas proteções abaixo.

1. Em `aidamsrib.com`, a primeira regra personalizada do WAF deve usar a ação Block e a expressão abaixo. Com um token temporário de leitura da zona e edição do WAF na variável `CLOUDFLARE_API_TOKEN`, execute `node cloudflare.mjs install` para instalar a regra e `node cloudflare.mjs check` para verificá-la. Nenhum desses comandos publica o site.

   ```text
   (http.host in {"aidamsrib.com" "www.aidamsrib.com"} and ip.src.country in {"CN" "RU" "IN"} and not (cf.verified_bot_category eq "Page Preview" and http.request.method in {"GET" "HEAD"} and http.request.uri.path in {"/" "/assets/social.jpg"}))
   ```

   A exceção permite apenas GET e HEAD na página inicial e na imagem de compartilhamento por robôs que a Cloudflare classifica como [Page Preview](https://developers.cloudflare.com/bots/concepts/bot/verified-bots/#legacy-categories). Imitar o nome do robô no User-Agent não libera o acesso. O comando de instalação atualiza a regra original na primeira posição. Se a expressão tiver sido personalizada, confira se outra regra ainda bloqueia as prévias.

2. Na conta da Cloudflare, configure um [redirecionamento em massa](https://developers.cloudflare.com/pages/how-to/redirect-to-custom-domain/) do endereço real do projeto em `pages.dev` para `https://aidamsrib.com/`. Inclua subdomínios e subcaminhos e preserve o caminho e a consulta. Assim, URLs individuais de implantação também passam pelo domínio protegido.

Associe `aidamsrib.com` e `www.aidamsrib.com` em **Pages → Custom domains**. Mantenha o proxy e o HTTPS ativos. Verifique a página e um arquivo como `/assets/seamstress.svg` em ambos os domínios. Para visitantes comuns, espere HTTP 403 na China, Rússia e Índia e HTTP 200 nos demais países. O teste automático verifica apenas o país de saída do executor. A localização depende do IP de saída, inclusive em VPNs. Teste também o redirecionamento do endereço principal e de uma implantação em `pages.dev`.

## Segurança

O arquivo `public/_headers` restringe a execução de scripts e a incorporação em outros sites. O carregador do Yew fica em um módulo externo da própria origem. A diretiva `wasm-unsafe-eval` permite compilar WebAssembly. O HSTS vale por 180 dias em cada host, sem preload. Mantenha HTTPS e certificados válidos inclusive durante migrações.

O GitHub Actions executa `cargo audit` em cada push para `main` e às terças-feiras. Vulnerabilidades conhecidas interrompem a implantação. Avisos de manutenção aparecem nos logs para acompanhamento. O fluxo de verificação geográfica também roda às terças-feiras. As verificações agendadas não publicam o site.

Para atualizar o cargo-audit, reveja a versão e o SHA-256 do arquivo de release no fluxo. Aplique o mesmo cuidado aos instaladores do rustup e wasm-bindgen em `build.sh`. Mantenha os segredos de implantação fora de `public/` e do histórico do Git.
