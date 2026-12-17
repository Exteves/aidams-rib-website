mod content;
mod order;

use content::{Footer, GettingStarted, Header, Research};
use order::Order;
use web_sys::HtmlDialogElement;
use yew::prelude::*;

struct Card {
    name: &'static str,
    front: &'static str,
    description: &'static str,
}

const CARDS: [Card; 3] = [
    Card {
        name: "Baltasar do Vale",
        front: "assets/farmer.svg",
        description: "Baltasar do Vale, agricultor",
    },
    Card {
        name: "Luz do Carmo",
        front: "assets/journalist.svg",
        description: "Luz do Carmo, jornalista",
    },
    Card {
        name: "Rosa dos Linhos",
        front: "assets/seamstress.svg",
        description: "Rosa dos Linhos, costureira",
    },
];

#[component]
fn App() -> Html {
    let dialog = use_node_ref();
    let selected = use_state(|| (2usize, false));
    let (index, back) = *selected;
    let card = &CARDS[index];
    let open = |i: usize| {
        let selected = selected.clone();
        let dialog = dialog.clone();
        Callback::from(move |event: MouseEvent| {
            if event.ctrl_key() || event.meta_key() || event.shift_key() || event.alt_key() {
                return;
            }
            if let Some(el) = dialog.cast::<HtmlDialogElement>()
                && el.show_modal().is_ok()
            {
                event.prevent_default();
                selected.set((i, false));
            }
        })
    };
    let prev = (index + CARDS.len() - 1) % CARDS.len();
    let next = (index + 1) % CARDS.len();
    let change = |i, side| {
        let selected = selected.clone();
        Callback::from(move |_| selected.set((i, side)))
    };
    let onkeydown = {
        let selected = selected.clone();
        Callback::from(move |event: KeyboardEvent| match event.key().as_str() {
            "ArrowLeft" => selected.set((prev, false)),
            "ArrowRight" => selected.set((next, false)),
            _ => (),
        })
    };
    html! {
        <>
          <Header />
          <main>
            <div class="opening">
            <section class="wrap hero">
              <div>
                <h1>{"Descubra as raízes da sua família."}</h1>
                <p>{"O AIdam’s Rib usa IA para ler certidões, reunir relatos e montar sua árvore genealógica com você, em português."}</p>
                <div class="actions">
                  <a class="primary" href="#comecar">{"Começar minha árvore"}</a>
                  <a href="#vitrine">{"Ver telas do projeto"}</a>
                </div>
              </div>
              <figure>
                <div class="deck">
                  {for CARDS.iter().enumerate().map(|(i,c)| html! {
                    <a href={c.front} onclick={open(i)}><img src={c.front} alt={c.description} /></a>
                  })}
                </div>
                <figcaption><a href={CARDS[2].front} onclick={open(2)} id="open">{"Ampliar cartas"}</a>{" do baralho Até Adão"}</figcaption>
              </figure>
            </section>
            </div>
            <content::Showcase />
            <Research />
            <section class="wrap ruled split" id="cartas">
              <div>
                <h2>{"Baralho Até Adão"}</h2>
                <p>{"Cada pessoa da árvore ganha uma carta ilustrada. O martelo indica a profissão, o olho destaca a aparência, o broto marca o resumo da vida e o troféu acompanha as conquistas."}</p>
                <p>{"Na carta de Rosa dos Linhos, personagem fictícia, o nascimento aparece no topo e o óbito no rodapé. Veja o que se sabe sobre ela."}</p>
                <a href={CARDS[2].front} id="rosa" onclick={open(2)}>{"Ver a carta de Rosa"}</a>
              </div>
              <div class="evidence">
              <img src={CARDS[2].front} alt={CARDS[2].description} loading="lazy" width="360" height="503" />
              <dl>
                <div><dt>{"Documentado"}</dt><dd>{"Rosa nasceu em São Luís, no Maranhão, em 1842."}</dd></div>
                <div><dt>{"Relato"}</dt><dd>{"Ensinou o ofício de costureira a aprendizes da vizinhança."}</dd></div>
                <div><dt>{"Hipótese"}</dt><dd>{"É possível que Rosa tivesse olhos verdes."}</dd></div>
              </dl>
              </div>
            </section>
            <Order />
            <GettingStarted />
          </main>
          <Footer />
          <dialog ref={dialog} aria-labelledby="name" {onkeydown}>
            <form method="dialog"><h2 id="name" aria-live="polite">{card.name}</h2><button aria-label="Fechar" autofocus=true>{"×"}</button></form>
            <img id="large" src={if back { "assets/back.svg" } else { card.front }}
              alt={if back { "Verso do baralho Até Adão" } else { card.description }} />
            <div class="controls">
              <button id="prev" aria-label="Carta anterior" onclick={change(prev,false)}>{"Anterior"}</button>
              <button id="flip" onclick={change(index,!back)}>{if back { "Ver frente" } else { "Ver verso" }}</button>
              <button id="next" aria-label="Próxima carta" onclick={change(next,false)}>{"Próxima"}</button>
            </div>
            <small>{"Personagens fictícios do baralho Até Adão"}</small>
          </dialog>
        </>
    }
}

#[cfg(target_arch = "wasm32")]
fn main() {
    yew::Renderer::<App>::new().hydrate();
}

// Pre-render the same component tree at build time for immediate reading without WASM.
#[cfg(not(target_arch = "wasm32"))]
#[tokio::main]
async fn main() {
    let body = yew::ServerRenderer::<App>::new().render().await;
    let js = std::env::args().nth(1).expect("nome do arquivo JavaScript");
    print!(
        "{}",
        include_str!("index.html")
            .replace("APP_JS", &js)
            .replace("APP_HTML", &body)
    );
}
