const gallery = document.querySelector('#gallery-image');
const caption = document.querySelector('#gallery-caption');
const picks = document.querySelectorAll('button[data-view]');
const screens = {
  home: ['Главный экран ZUI', 'Включайте только те сервисы, которые нужны.'],
  test: ['Экран тестирования Zapret с волной прогресса', 'Сравнивайте пресеты и открывайте подробности проверок.'],
  light: ['Настройки ZUI в светлой теме', 'Меняйте тему, акцент и внешний вид окна.']
};
for (const pick of picks) {
  pick.addEventListener('click', () => {
    const view = pick.dataset.view;
    if (!Object.hasOwn(screens, view) || pick.getAttribute('aria-pressed') === 'true') return;
    for (const candidate of picks) candidate.setAttribute('aria-pressed', String(candidate === pick));
    gallery.src = 'assets/' + view + '.webp';
    gallery.alt = screens[view][0];
    caption.textContent = screens[view][1];
    if (!matchMedia('(prefers-reduced-motion: reduce)').matches) {
      gallery.animate([{opacity:.55,transform:'translateY(4px)'},{opacity:1,transform:'none'}],{duration:280,easing:'ease-out'});
    }
  });
}
