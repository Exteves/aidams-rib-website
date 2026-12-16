use yew::prelude::*;

#[component]
pub fn Header() -> Html {
    html! {
        <header id="inicio">
          <div class="wrap bar">
            <a href="#inicio"><img class="logo" src="assets/aidams-rib-horizontal-reversed.svg" alt="AIdam’s Rib" /></a>
            <nav aria-label="Principal">
              <a href="#pesquisa">{"Como funciona"}</a>
              <a href="#cartas">{"Baralho"}</a>
              <a href="#encomendar">{"Encomendar"}</a>
              <a href="#duvidas">{"Dúvidas"}</a>
            </nav>
            <a class="github" href="https://github.com/Exteves/aidamsrib">
              <svg viewBox="0 0 16 16" width="20" height="20" fill="currentColor" aria-hidden="true"><path d="M8 0a8 8 0 0 0-2.53 15.59c.4.07.55-.17.55-.39v-1.49c-2.23.48-2.7-1.07-2.7-1.07-.36-.92-.89-1.17-.89-1.17-.73-.5.05-.49.05-.49.81.06 1.23.83 1.23.83.72 1.22 1.88.87 2.34.66.07-.52.28-.87.51-1.07-1.78-.2-3.65-.89-3.65-3.96 0-.88.31-1.59.83-2.15-.08-.2-.36-1.02.08-2.12 0 0 .67-.22 2.2.82A7.6 7.6 0 0 1 8 3.72c.68 0 1.36.09 2 .27 1.53-1.04 2.2-.82 2.2-.82.44 1.1.16 1.92.08 2.12.52.56.83 1.27.83 2.15 0 3.08-1.88 3.75-3.66 3.95.29.25.54.74.54 1.49v2.32c0 .22.15.46.55.39A8 8 0 0 0 8 0Z"/></svg>{"GitHub"}</a>
          </div>
        </header>
    }
}

#[component]
pub fn Research() -> Html {
    html! {
        <section class="wrap ruled" id="pesquisa">
          <h2>{"Como funciona"}</h2>
          <div class="steps">
            <article>
              <svg viewBox="0 0 32 32" aria-hidden="true"><path d="M3 5h21v15H12l-7 5v-5H3zM9 11h9M9 15h6M28 12v13h-3v4l-6-4h-5"/></svg>
              <h3>{"Conte o que você sabe"}</h3>
              <p>{"Um apelido, uma cidade ou uma história da sua avó já dão uma pista. O agente faz uma pergunta por vez."}</p>
            </article>
            <article>
              <svg viewBox="0 0 32 32" aria-hidden="true"><path d="M15 28H5V3h14l6 6v5M18 3v7h7M10 12h4M10 17h4M25 25l5 5"/><circle cx="21" cy="21" r="6"/></svg>
              <h3>{"Confira as fontes"}</h3>
              <p>{"O agente lê os documentos e indica a página e o trecho que sustentam cada vínculo. Você revisa e aprova as mudanças."}</p>
            </article>
            <article>
              <svg viewBox="0 0 32 32" aria-hidden="true"><path d="M12 3h8v6h-8zM3 22h8v6H3zM21 22h8v6h-8zM16 9v7M7 22v-6h18v6"/></svg>
              <h3>{"Explore sua árvore"}</h3>
              <p>{"Navegue pelos ramos da família em árvore ou leque. Abra o perfil de cada pessoa para consultar datas, lugares e documentos."}</p>
            </article>
          </div>
        </section>
    }
}

#[component]
pub fn GettingStarted() -> Html {
    html! {
        <section class="wrap ruled split" id="comecar">
          <div>
            <h2>{"Comece pela família de exemplo"}</h2>
            <p>{"Abra o repositório em um agente de código, como Codex ou Claude Code. Depois de preparar o ambiente, peça ao agente “Instale a árvore de exemplo” para explorar uma família fictícia."}</p>
            <a class="primary" href="https://github.com/Exteves/aidamsrib/blob/main/docs/getting-started.md">{"Guia de primeiros passos"}</a>
          </div>
          <div id="duvidas">
            <h2>{"Dúvidas frequentes"}</h2>
            <details><summary>{"O projeto é gratuito?"}</summary><p>{"Sim, para pesquisa pessoal e familiar. A encomenda do baralho impresso é opcional e paga à parte. O agente de IA e a emissão de certidões podem ter custos próprios. Consulte a "}<a href="assets/aidamsrib-LICENSE.txt">{"licença"}</a>{"."}</p></details>
            <details><summary>{"O que preciso para começar?"}</summary><p>{"Um computador com Ubuntu, Debian ou WSL no Windows, um agente de código com acesso ao terminal e uma conta gratuita no FamilySearch."}</p></details>
            <details><summary>{"Quais dados preciso enviar para pedir um orçamento?"}</summary><p>{"Basta informar a quantidade de cartas. O cálculo acontece no seu navegador. O botão abre um rascunho no seu aplicativo de e-mail e você decide se quer enviá-lo. Não inclua fotos, certidões ou dados de familiares no primeiro contato."}</p></details>
            <details><summary>{"Onde ficam os dados da minha família?"}</summary><p>{"A árvore e os documentos ficam na pasta do projeto no seu computador. O agente de IA pode enviar conteúdo ao provedor do modelo. Confira as configurações de privacidade antes de usar documentos pessoais."}</p></details>
            <details><summary>{"Posso levar a árvore para outro programa?"}</summary><p>{"Sim. Peça ao agente para exportar a árvore em GEDCOM, formato aceito por outros programas de genealogia."}</p></details>
          </div>
        </section>
    }
}

#[component]
pub fn Footer() -> Html {
    html! {
        <footer><div class="wrap bar"><a href="#inicio">{"Voltar ao início"}</a><a href="https://github.com/Exteves/aidamsrib">{"AIdam’s Rib no GitHub"}</a></div></footer>
    }
}
