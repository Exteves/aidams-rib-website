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

#[component]
pub fn Showcase() -> Html {
    let screens = [
        (
            "Leque",
            "assets/vitrine/leque.jpg",
            "Veja quatro gerações de uma vez. Cada faixa do leque reúne os antepassados de uma geração.",
            "Leque de Rosa dos Linhos com os ramos paterno e materno em cores diferentes",
        ),
        (
            "Árvore",
            "assets/vitrine/arvore.jpg",
            "Siga os vínculos de Rosa até os pais e avós. Escolha outra pessoa na árvore para explorar o ramo dela.",
            "Rosa ligada aos pais Antônio e Clara e aos quatro avós em três colunas",
        ),
        (
            "Perfil",
            "assets/vitrine/perfil.jpg",
            "Confira de onde veio cada informação. O caderno de memórias da família conta que Rosa era costureira.",
            "Perfil de Rosa com os relatos sobre nascimento e profissão ao lado da carta ilustrada",
        ),
        (
            "Linha do tempo",
            "assets/vitrine/tempo.jpg",
            "Acompanhe a família pelo mapa, década a década. Nos anos 1750, os registros apontam para três cidades do Maranhão.",
            "Mapa com eventos familiares em Alcântara, São Luís e Caxias na década de 1750",
        ),
    ];
    let current = use_state(|| 0usize);
    let (title, src, caption, alt) = screens[*current];
    html! {
        <section class="wrap ruled showcase" id="vitrine" aria-labelledby="showcase-heading">
          <div>
            <h2 id="showcase-heading">{"A família de Rosa no AIdam’s Rib"}</h2>
            <p>{"Explore as telas do projeto com uma família fictícia."}</p>
          </div>
          <ul class="screen-picker" aria-label="Telas do projeto">
              {for screens.iter().enumerate().map(|(index, &(name, path, _, _))| {
                  let current = current.clone();
                  let active = *current == index;
                  let onclick = Callback::from(move |event: MouseEvent| {
                      if !event.ctrl_key() && !event.meta_key() && !event.shift_key() && !event.alt_key() {
                          event.prevent_default();
                          current.set(index);
                      }
                  });
                  html! {
                    <li>
                    <a href={path} {onclick} aria-current={active.to_string()} aria-controls="screen">
                      <svg width="23" height="23" viewBox="0 0 24 24" aria-hidden="true">
                        <path d={match index {
                          0 => "M2 18a10 10 0 0 1 20 0H2Zm5 0a5 5 0 0 1 10 0M12 8v5M5 11l3.5 3.5M19 11l-3.5 3.5",
                          1 => "M9 3h6v5H9zM3 16h6v5H3zm12 0h6v5h-6zM12 8v4m-6 4v-4h12v4",
                          2 => "M4 3h16v18H4zM15 10a3 3 0 1 1-6 0 3 3 0 0 1 6 0ZM7 18c0-5 10-5 10 0",
                          _ => "M3 12h4m4 0h10M9 10a2 2 0 1 1 0 4 2 2 0 0 1 0-4Zm0 0V4m7 8v7m-2 0h4M7 4h4",
                        }}/>
                      </svg>
                      {name}
                    </a>
                    </li>
                  }
              })}
          </ul>
          <figure id="screen" aria-live="polite" aria-atomic="true">
            <a href={src} target="_blank" rel="noopener" aria-label={format!("Ampliar imagem de {title} em nova aba")}>
              <img {src} {alt} loading="lazy" width="1920" height="1065" />
              <span>{"Ampliar imagem"}<svg width="18" height="18" viewBox="0 0 24 24" aria-hidden="true"><path d="M3 9V3h6m6 0h6v6m0 6v6h-6m-6 0H3v-6"/></svg></span>
            </a>
            <figcaption>{caption}</figcaption>
          </figure>
        </section>
    }
}
