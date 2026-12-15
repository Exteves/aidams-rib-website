# AIdam’s Rib

Vitrine em português do [projeto de genealogia](https://github.com/Exteves/aidamsrib). Abra [public/index.html](public/index.html) diretamente no navegador. Não há compilação, backend, coleta de dados ou dependências externas em tempo de execução.

A identidade, os estilos base e as cartas fictícias vêm do projeto original. As licenças do projeto e da Source Sans 3 estão em [public/assets](public/assets). Nunca copie árvores privadas para a pasta pública.

## Testes e publicação no Cloudflare Pages

Use Node.js 24 e execute `npm test`. Não há dependências para instalar. Os testes verificam o JavaScript, as referências a arquivos e seções, o diretório de publicação e a lógica de configuração do firewall.

O [GitHub Actions](https://github.com/Exteves/aidams-rib-website/actions/workflows/cloudflare.yml) executa os testes a cada push para `main`. A publicação usa a integração do Cloudflare Pages com o GitHub. Configure o projeto com estes valores.

| Campo | Valor |
| --- | --- |
| Repositório | `Exteves/aidams-rib-website` |
| Branch de produção | `main` |
| Prévia de outras branches | Desativada |
| Diretório raiz | Raiz do repositório |
| Comando de build | `npm test` |
| Diretório de saída | `public` |
| Variável de build | `NODE_VERSION=24` |

O Pages executa os testes antes de publicar, independentemente do GitHub Actions. Se os testes falharem, a versão anterior continua disponível. Para desfazer uma alteração, reverta o commit em `main`. A integração nativa não precisa de um token da Cloudflare no GitHub.

## Acesso pelo Brasil

A restrição fica na Cloudflare. O código deste repositório público pode ser lido de qualquer país. Antes de publicar, confira as duas proteções abaixo.

1. Em `aidamsrib.com`, a primeira regra personalizada do WAF deve usar a ação Block e a expressão abaixo. Com um token temporário de leitura da zona e edição do WAF na variável `CLOUDFLARE_API_TOKEN`, execute `node cloudflare.mjs install` para instalar a regra e `node cloudflare.mjs check` para verificá-la. Nenhum desses comandos publica o site.

   ```text
   (http.host in {"aidamsrib.com" "www.aidamsrib.com"} and ip.src.country ne "BR")
   ```

2. Na conta da Cloudflare, configure um [redirecionamento em massa](https://developers.cloudflare.com/pages/how-to/redirect-to-custom-domain/) do endereço real do projeto em `pages.dev` para `https://aidamsrib.com/`. Inclua subdomínios e subcaminhos e preserve o caminho e a consulta. Assim, URLs individuais de implantação também passam pelo domínio protegido.

Associe `aidamsrib.com` e `www.aidamsrib.com` em **Pages → Custom domains**. Mantenha o proxy e o HTTPS ativos. Verifique a página e um arquivo como `/assets/seamstress.svg` em ambos os domínios. Espere HTTP 200 no Brasil e 403 fora do país. A localização depende do IP de saída, inclusive em VPNs. Teste também o redirecionamento do endereço principal e de uma implantação em `pages.dev`.
