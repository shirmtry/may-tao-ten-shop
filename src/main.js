const $ = (s, r = document) => r.querySelector(s);
const $$ = (s, r = document) => Array.from(r.querySelectorAll(s));
const store = {
  get(k, d) { try { const v = JSON.parse(localStorage.getItem('tool:' + k)); return v === null || v === undefined ? d : v; } catch (e) { return d; } },
  set(k, v) { try { localStorage.setItem('tool:' + k, JSON.stringify(v)); } catch (e) {} }
};
const fmt = (n, d = 0) => Number(n || 0).toLocaleString('vi-VN', { maximumFractionDigits: d });
const vnd = (n) => fmt(Math.round(Number(n) || 0)) + '₫';
const esc = (s) => String(s).replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
let __toastTimer;
function toast(msg) {
  const t = $('#toast'); if (!t) return;
  t.textContent = msg; t.classList.add('show');
  clearTimeout(__toastTimer); __toastTimer = setTimeout(() => t.classList.remove('show'), 2200);
}
function download(name, content, type = 'text/plain') {
  const b = content instanceof Blob ? content : new Blob([content], { type: type + ';charset=utf-8' });
  const a = document.createElement('a'); a.href = URL.createObjectURL(b); a.download = name; a.click();
  setTimeout(() => URL.revokeObjectURL(a.href), 1500);
}
async function copy(text) {
  try { await navigator.clipboard.writeText(text); toast('Đã copy!'); }
  catch (e) { toast('Không copy tự động được — hãy bôi đen và copy thủ công'); }
}

// ---------- logic của tool ----------
const DATA = {
  'Thời trang': ['Nhà Xinh', 'Mây', 'Lụa', 'Gió', 'Nắng', 'Vải', 'Kim', 'Áo'],
  'Đồ ăn': ['Bếp Nhỏ', 'Măm', 'Cơm', 'Bánh', 'Trà', 'Cà Phê', 'Ngon', 'Nóng'],
  'Mỹ phẩm': ['Da Mềm', 'Hoa', 'Sương', 'Sen', 'Glow', 'Mịn', 'Tinh', 'Nắng'],
  'Handmade': ['Tỉ Mỉ', 'Gỗ', 'Len', 'Đất', 'Thủ Công', 'Mộc', 'Khéo', 'Xinh'],
  'Thú cưng': ['Mochi', 'Bông', 'Cún', 'Mèo', 'Paw', 'Miu', 'Bụi', 'Tròn'],
  'Công nghệ': ['Tech', 'Smart', 'Byte', 'Pixel', 'Nhanh', 'Gọn', 'Hub', 'Lab'],
  'Nhà cửa': ['Tổ Ấm', 'Gỗ', 'Nhà', 'An', 'Nệm', 'Đèn', 'Mộc', 'Gọn'],
  'Quà tặng': ['Hộp Nhỏ', 'Trao', 'Tặng', 'Yêu', 'Thơm', 'Xinh', 'Quà', 'Gói']
};
const A = ['Cỏ', 'Mây', 'Nắng', 'Mưa', 'Gạo', 'Gió', 'Sen', 'Trúc', 'Bông', 'Táo', 'Mơ', 'Dừa', 'Sóc', 'Vịt', 'Mèo'];
const B = ['Store', 'Shop', 'Studio', 'House', 'Corner', 'Garden', 'Home', 'Box', 'Co', 'Lab'];
const S = {
  cute: (w) => ['Bé ' + w, 'Nhà ' + w, w + ' Xinh', w + ' Nhỏ', 'Mèo ' + w, 'Cún ' + w, w + ' Bông', 'Góc ' + w],
  sang: (w) => [w + ' Atelier', w + ' & Co.', 'Maison ' + w, w + ' Signature', w + ' Boutique', 'The ' + w, w + ' House', w + ' Élan'],
  toigian: (w) => [w + '.', 'by ' + w, w + ' Co', w + ' Small', 'just ' + w, w + ' Daily', 'mono ' + w, w + ' mini'],
  vui: (w) => [w + ' Ơi!', 'Hội ' + w, 'Team ' + w, w + ' Vui', 'Cà Khịa ' + w, w + ' Chúa', 'Xưởng ' + w, w + ' Tưng Tửng'],
  viet: (w) => [w + ' Quán', w + ' Nhà Mình', w + ' Của Tôi', 'Tiệm ' + w, 'Xưởng ' + w, w + ' Quê', w + ' Phố', 'Vườn ' + w]
};
const cats = Object.keys(DATA);
$('#cat').innerHTML = cats.map((c) => '<option>' + c + '</option>').join('');
let favs = store.get('favs', []);
function pick(arr) { return arr[Math.floor(Math.random() * arr.length)]; }
function gen() {
  const cat = $('#cat').value, style = $('#style').value;
  const words = DATA[cat];
  const set = new Set();
  let guard = 0;
  while (set.size < 12 && guard++ < 300) {
    const w = pick(words);
    const pattern = pick(S[style]);
    let name = pattern(w);
    if (Math.random() < 0.35) name = name + ' ' + pick(A);
    if (Math.random() < 0.3) name = name + ' ' + pick(B);
    set.add(name.trim().replace(/\s+/g, ' '));
  }
  $('#results').innerHTML = Array.from(set).map((n) =>
    '<div class="list-item" style="padding:6px"><button class="name-chip" data-name="' + esc(n) + '">' + esc(n) + '</button><button class="btn sm" data-fav="' + esc(n) + '" title="Lưu tên">⭐</button></div>'
  ).join('');
}
function renderFavs() {
  $('#favs').innerHTML = favs.length
    ? favs.map((n) => '<div class="list-item"><span>⭐ ' + esc(n) + '</span><button class="btn sm danger" data-unfav="' + esc(n) + '">✕</button></div>').join('')
    : '<div class="empty">Chưa lưu tên nào. Bấm ⭐ ở một gợi ý bạn thích nhé!</div>';
}
$('#btn-gen').addEventListener('click', gen);
$('#results').addEventListener('click', (e) => {
  const chip = e.target.closest('[data-name]');
  const fav = e.target.closest('[data-fav]');
  if (chip) copy(chip.dataset.name);
  if (fav) {
    const n = fav.dataset.fav;
    if (!favs.includes(n)) { favs.push(n); store.set('favs', favs); renderFavs(); toast('Đã lưu: ' + n); }
    else toast('Tên này đã có trong danh sách lưu');
  }
});
$('#favs').addEventListener('click', (e) => {
  const b = e.target.closest('[data-unfav]');
  if (!b) return;
  favs = favs.filter((n) => n !== b.dataset.unfav);
  store.set('favs', favs); renderFavs();
});
renderFavs(); gen();
