use web_sys::HtmlInputElement;
use yew::prelude::*;

const EMAIL: &str = "mirandarenan.e@gmail.com";
const MIN_PRICE: u64 = 5;
const MAX_PRICE: u64 = 9;

fn estimate(count: &str) -> Option<(u64, u64)> {
    let n = u64::from(count.parse::<u32>().ok()?);
    (n > 0).then_some((n * MIN_PRICE, n * MAX_PRICE))
}

#[component]
pub fn Order() -> Html {
    let ready = use_state(|| false);
    {
        let ready = ready.clone();
        use_effect_with((), move |_| ready.set(true));
    }
    let count = use_state(|| "30".to_owned());
    let oninput = {
        let count = count.clone();
        Callback::from(move |event: InputEvent| {
            count.set(event.target_unchecked_into::<HtmlInputElement>().value());
        })
    };
    let range = estimate(&count);
    let quantity = match range {
        Some(_) if *ready => format!("Quantidade%20de%20cartas%3A%20{}", *count),
        _ => String::new(),
    };
    let contact = format!(
        "mailto:{EMAIL}?subject=Baralho%20At%C3%A9%20Ad%C3%A3o&body=Ol%C3%A1%21%20Gostaria%20de%20um%20or%C3%A7amento%20para%20o%20baralho%20da%20minha%20fam%C3%ADlia.%0A{quantity}"
    );
    html! {
        <section id="encomendar" class="order">
          <div class="wrap split">
            <div>
              <h2>{"Encomende o baralho da sua família"}</h2>
              <p>{"Uma carta para cada pessoa, com ilustração e um pouco da sua história. Preparamos o baralho completo da sua família e imprimimos em tamanho padrão de pôquer (63 × 88 mm)."}</p>
              <p>{"Para encomendar, basta entrar em contato. Você pode começar só com o número de pessoas."}</p>
              <a class="primary" id="contact" href={contact}>{"Pedir orçamento por e-mail"}</a>
              <span class="address">{EMAIL}</span>
            </div>
            <div class="quote">
              <h3>{format!("R$ {MIN_PRICE} a R$ {MAX_PRICE} por carta")}</h3>
              <label for="quantity">{"Quantas pessoas entram no baralho?"}</label>
              <input id="quantity" type="number" inputmode="numeric" min="1" step="1"
                disabled={!*ready} value={(*count).clone()} {oninput} aria-describedby="total" />
              <output id="total" for="quantity" aria-live="polite">
                {match range {
                    Some((low, high)) => format!("Estimativa: R$ {low} a R$ {high}"),
                    None => "Digite um número inteiro maior que zero.".to_owned(),
                }}
              </output>
              <p>{"O preço final depende da quantidade e dos detalhes de cada carta. Frete à parte."}</p>
            </div>
          </div>
        </section>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn estimate_is_per_person() {
        assert_eq!(estimate("1"), Some((5, 9)));
        assert_eq!(estimate("30"), Some((150, 270)));
        for invalid in ["", "0", "-1", "3.5", "1e4"] {
            assert_eq!(estimate(invalid), None);
        }
    }
}
