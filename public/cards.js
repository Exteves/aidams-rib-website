const cards = [...document.querySelectorAll('[data-card]')];
const viewer = document.querySelector('dialog');
const large = document.querySelector('#large');
const flip = document.querySelector('#flip');
const nameLabel = document.querySelector('#name');
nameLabel.setAttribute('aria-live', 'polite');

let current;
function showCard(index, back = false) {
  current = (index + cards.length) % cards.length;
  const card = cards[current];
  nameLabel.textContent = card.dataset.card;
  large.src = back ? 'assets/back.svg' : card.href;
  large.alt = back ? 'Verso do baralho Até Adão' : card.querySelector('img').alt;
  flip.textContent = back ? 'Ver frente' : 'Ver verso';
}

for (const link of document.querySelectorAll('[data-card], #open, #rosa')) {
  link.addEventListener('click', event => {
    if (event.ctrlKey || event.metaKey || event.shiftKey || event.altKey) return;
    event.preventDefault();
    showCard(cards.findIndex(card => card.href === link.href));
    viewer.showModal();
  });
}

flip.onclick = () => showCard(current, large.src === cards[current].href);
document.querySelector('#prev').onclick = () => showCard(current - 1);
document.querySelector('#next').onclick = () => showCard(current + 1);
viewer.onkeydown = event => {
  if (event.key === 'ArrowLeft') showCard(current - 1);
  if (event.key === 'ArrowRight') showCard(current + 1);
};
