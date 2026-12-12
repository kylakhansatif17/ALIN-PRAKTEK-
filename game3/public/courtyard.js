const TILE = 16;
const COLUMNS = 48;
const ROWS = 32;
const WIDTH = 240;
const HEIGHT = 160;
const SPAWN = [23, 14];
const SIGNPOST = { x: 22, y: 14, type: 'signpost' };

export const encounterNames = Object.freeze(['Trainer', 'Slime Lumut', 'Slime Embun', 'Slime Senja']);

const encounters = [
  { x: 26, y: 14, sprite: 'trainer' },
  { x: 11, y: 11, sprite: 'moss-monster' },
  { x: 38, y: 18, sprite: 'moss-monster', filter: 'hue-rotate(95deg)' },
  { x: 10, y: 24, sprite: 'moss-monster', filter: 'hue-rotate(295deg)' },
];

const terrain = Array.from({ length: ROWS }, () => Array(COLUMNS).fill('lawn'));
const scenery = [SIGNPOST];

function paint(kind, left, top, right, bottom) {
  for (let y = top; y <= bottom; y++) terrain[y].fill(kind, left, right + 1);
}

function at(x, y) {
  return terrain[y]?.[x] ?? 'edge';
}

// Clearings and paths link the tower, west grove, flower meadow and pond.
paint('tall', 6, 8, 15, 14);
paint('tall', 4, 11, 8, 15);
paint('tall', 31, 19, 44, 26);
paint('tall', 34, 17, 44, 24);
paint('tall', 32, 25, 40, 28);
paint('flowers', 6, 22, 16, 26);
paint('flowers', 8, 27, 13, 28);
paint('flowers', 28, 10, 31, 13);
paint('flowers', 32, 6, 38, 8);

paint('path', 9, 12, 10, 23);
paint('path', 9, 15, 20, 16);
paint('path', 14, 9, 15, 16);
paint('path', 14, 8, 21, 9);
paint('path', 8, 23, 11, 25);
paint('path', 10, 24, 24, 25);
paint('path', 23, 16, 24, 30);
paint('path', 27, 15, 40, 16);
paint('path', 32, 9, 33, 16);
paint('path', 32, 9, 40, 10);
paint('path', 39, 10, 40, 18);
paint('path', 37, 17, 40, 18);
paint('path', 29, 16, 30, 25);
paint('path', 23, 24, 31, 25);
paint('path', 30, 25, 33, 26);

paint('stone', 19, 12, 28, 17);
paint('stone', 20, 11, 27, 18);
paint('tower', 21, 8, 26, 12);
scenery.push({ x: 23, y: 12, type: 'tower' });

const pondBanks = [[37, 41], [35, 43], [34, 44], [34, 44], [34, 43], [35, 43], [36, 42], [38, 40]];
pondBanks.forEach(([left, right], row) => paint('water', left, 20 + row, right, 20 + row));

function tree(x, y) {
  paint('tree', x, y, x, y);
  scenery.push({ x, y, type: 'tree' });
}

// A continuous treeline frames the map, with a few trunks set into the clearing.
for (let x = 1; x < COLUMNS - 1; x++) {
  tree(x, 1);
  if (x % 3 === 1) tree(x, 2);
  if (x < 22 || x > 25) tree(x, ROWS - 1);
}
tree(46, 2);
for (let y = 3; y < ROWS - 1; y++) {
  tree(1, y);
  tree(46, y);
  if (y % 4 === 0) tree(2, y);
  if (y % 4 === 2) tree(45, y);
}
for (const [x, y] of [
  [5, 5], [6, 6], [8, 5], [10, 6], [12, 5], [16, 5], [17, 6], [19, 5],
  [23, 4], [25, 5], [27, 4], [29, 6], [30, 5], [34, 4], [36, 5], [40, 5], [42, 7],
  [5, 9], [6, 11], [5, 14], [8, 11], [10, 9], [12, 8], [13, 12], [17, 11],
  [6, 17], [8, 18], [12, 18], [14, 19], [17, 19], [18, 21], [21, 21], [26, 22],
  [4, 21], [5, 23], [4, 26], [6, 28], [8, 29], [13, 29], [16, 28], [18, 27],
  [20, 29], [27, 28], [29, 29], [31, 28], [33, 29], [41, 29], [44, 29],
  [29, 9], [31, 11], [35, 12], [37, 13], [42, 12], [43, 14], [42, 17], [44, 18],
  [35, 17], [32, 20], [32, 23], [33, 27], [44, 27],
]) tree(x, y);

for (const [x, y] of [[20, 13], [27, 13], [19, 17], [28, 17], [22, 21], [25, 21]]) {
  scenery.push({ x, y, type: 'lantern' });
}

for (const [id, encounter] of encounters.entries()) {
  scenery.push({ ...encounter, type: 'actor', id });
}

function canEnter(x, y) {
  return x > 0 && x < COLUMNS - 1 && y > 0 && y < ROWS - 1 &&
    !['tower', 'tree', 'water'].includes(at(x, y)) &&
    (x !== SIGNPOST.x || y !== SIGNPOST.y) &&
    !encounters.some(npc => npc.x === x && npc.y === y);
}

const grassColors = ['#b5dd9c', '#b8e0a0', '#bae2a2', '#b2da99'];
const pathColors = ['#f6dde6', '#f8e1ea', '#f3d9e3', '#f6dde6'];
const stoneColors = ['#ead9f4', '#efe0f7', '#e6d4f1', '#f1e4f8'];

function rect(ctx, color, x, y, w, h) {
  ctx.fillStyle = color;
  ctx.fillRect(x, y, w, h);
}

function drawGround(ctx, tx, ty, time) {
  const kind = at(tx, ty);
  const x = tx * TILE;
  const y = ty * TILE;
  const seed = (Math.imul(tx + 1, 73856093) ^ Math.imul(ty + 1, 19349663)) >>> 0;
  const variant = seed % 4;
  const fleckX = x + 3 + ((seed >>> 5) % 8);
  const fleckY = y + 3 + ((seed >>> 12) % 9);

  if (kind === 'water') {
    rect(ctx, '#8fd0f0', x, y, 16, 16);
    if (at(tx, ty - 1) !== 'water') {
      rect(ctx, '#d993b4', x, y, 16, 2);
      rect(ctx, '#c4ecff', x, y + 2, 16, 2);
    }
    if (at(tx, ty + 1) !== 'water') {
      rect(ctx, '#c4ecff', x, y + 11, 16, 3);
      rect(ctx, '#e8a9c6', x, y + 14, 16, 2);
    }
    if (at(tx - 1, ty) !== 'water') {
      rect(ctx, '#e8a9c6', x, y, 2, 16);
      rect(ctx, '#c4ecff', x + 2, y + 2, 2, 12);
    }
    if (at(tx + 1, ty) !== 'water') {
      rect(ctx, '#e8a9c6', x + 14, y, 2, 16);
      rect(ctx, '#c4ecff', x + 12, y + 2, 2, 12);
    }
    const phase = Math.floor(time / 230) + variant;
    const waveX = x + 4 + (phase % 4);
    const waveY = y + 5 + ((seed >>> 8) % 5);
    rect(ctx, '#74bde4', x + 5, y + 11, 6, 1);
    if (variant !== 0) rect(ctx, '#ffffff', waveX, waveY, phase % 2 ? 4 : 3, 1);
    if (seed % 13 === 0) {
      rect(ctx, '#397c65', x + 6, y + 5, 5, 4);
      rect(ctx, '#85ae67', x + 7, y + 5, 3, 2);
      rect(ctx, '#f2b1bc', x + 8, y + 4, 2, 1);
    }
    return;
  }

  if (kind === 'path') {
    rect(ctx, pathColors[variant], x, y, 16, 16);
    const hasPaving = (col, row) => ['path', 'stone', 'tower'].includes(at(col, row));
    if (!hasPaving(tx, ty - 1)) rect(ctx, '#fff0f5', x, y, 16, 2);
    if (!hasPaving(tx, ty + 1)) rect(ctx, '#e3b4c8', x, y + 14, 16, 2);
    if (!hasPaving(tx - 1, ty)) rect(ctx, '#fff0f5', x, y, 2, 16);
    if (!hasPaving(tx + 1, ty)) rect(ctx, '#e9bfd0', x + 14, y, 2, 16);
    rect(ctx, variant % 2 ? '#e8b8cc' : '#ffffff', fleckX, fleckY, 2, 1);
    return;
  }

  if (kind === 'stone' || kind === 'tower') {
    rect(ctx, '#b79bd6', x, y, 16, 16);
    const isPlaza = (col, row) => ['stone', 'tower'].includes(at(col, row));
    if (!isPlaza(tx, ty - 1)) rect(ctx, '#ffe39a', x, y, 16, 2);
    if (!isPlaza(tx, ty + 1)) rect(ctx, '#9a7cc0', x, y + 14, 16, 2);
    if (!isPlaza(tx - 1, ty)) rect(ctx, '#ffe39a', x, y, 2, 16);
    if (!isPlaza(tx + 1, ty)) rect(ctx, '#9a7cc0', x + 14, y, 2, 16);
    rect(ctx, stoneColors[variant], x + 2, y + 2, 12, 12);
    rect(ctx, '#fbf3ff', x + 2, y + 2, 12, 1);
    rect(ctx, '#c3abdd', x + 3, y + 13, 11, 1);
    if (ty === 16 && (tx === 23 || tx === 24)) {
      rect(ctx, '#ffd96a', x + (tx === 23 ? 10 : 2), y + 4, 4, 8);
    }
    return;
  }

  const dense = kind === 'tall';
  rect(ctx, dense ? '#a6d68e' : grassColors[variant], x, y, 16, 16);
  if (dense || variant > 0) {
    const sway = (Math.floor(time / 200) + variant) % 4 === 0 ? 1 : 0;
    rect(ctx, '#92c87c', fleckX, fleckY, 3, 3);
    rect(ctx, '#d8f2bd', fleckX + (dense ? sway : 0), fleckY - 1, 1, 2);
    if (dense) {
      rect(ctx, '#86bd72', x + 3, y + 12, 5, 2);
      rect(ctx, '#ffc2da', x + 3 + sway, y + 9, 1, 3);
      rect(ctx, '#ffffff', x + 6 + sway, y + 10, 1, 2);
    }
  }
  if (kind === 'flowers' && variant !== 0) {
    const petals = ['#ff8fbe', '#ffd96a', '#ffffff', '#c9a6ee'];
    rect(ctx, '#7fb36c', fleckX + 1, fleckY + 1, 1, 3);
    rect(ctx, petals[variant], fleckX, fleckY - 1, 3, 3);
    rect(ctx, '#cb8757', fleckX + 1, fleckY, 1, 1);
    if (variant === 3) rect(ctx, '#f4d881', x + 12, y + 4, 2, 2);
  }
}

function drawTree(ctx, x, y, lighter) {
  const bloom = lighter ? '#ffc4dc' : '#ffa9cc';
  rect(ctx, '#8fbf7c', x - 2, y + 11, 20, 3);
  rect(ctx, '#9b6b6b', x + 6, y + 3, 4, 10);
  rect(ctx, bloom, x - 1, y - 8, 18, 13);
  rect(ctx, bloom, x + 3, y - 13, 10, 21);
  rect(ctx, bloom, x - 4, y - 3, 24, 7);
  rect(ctx, '#ffdcea', x + 2, y - 9, 6, 3);
  for (const [dx, dy] of [[0, -3], [11, -6], [5, 1], [14, 0], [8, -11]]) {
    rect(ctx, '#ffffff', x + dx, y + dy, 2, 2);
  }
  rect(ctx, '#e8609a', x + 4, y - 3, 2, 2);
  rect(ctx, '#e8609a', x + 13, y + 3, 2, 2);
}

function triangle(ctx, color, cx, baseY, halfWidth, height) {
  for (let row = 0; row < height; row++) {
    const half = Math.max(1, Math.round(halfWidth * (row + 1) / height));
    rect(ctx, color, cx - half, baseY - height + row, half * 2, 1);
  }
}

// Istana menempati ruang yang sama dengan menara lama, jadi tabrakan tidak berubah.
function drawTower(ctx) {
  const x = 21 * TILE;
  const y = 8 * TILE;
  const put = (color, dx, dy, w, h) => rect(ctx, color, x + dx, y + dy, w, h);
  const spire = (cx, baseY, half, height) => {
    triangle(ctx, '#8f68cc', x + cx, y + baseY, half, height);
    put('#ffd96a', cx, baseY - height - 7, 1, 7);
    put('#f0589a', cx + 1, baseY - height - 7, 6, 3);
  };
  const window_ = (dx, dy) => {
    put('#ffd96a', dx + 1, dy, 4, 1);
    put('#ffd96a', dx, dy + 1, 6, 8);
  };
  put('#c9a6c0', -4, 72, 104, 7);
  for (const dx of [2, 76]) {
    put('#ffabd0', dx, 22, 18, 52);
    put('#f493c0', dx, 22, 5, 52);
    put('#fff0f5', dx - 2, 20, 22, 4);
    spire(dx + 9, 20, 13, 22);
    window_(dx + 6, 32);
    window_(dx + 6, 52);
  }
  put('#ffabd0', 34, 10, 28, 40);
  put('#f493c0', 34, 10, 8, 40);
  put('#fff0f5', 32, 8, 32, 4);
  spire(48, 8, 18, 26);
  window_(45, 18);
  window_(45, 34);
  put('#fff3f7', 18, 44, 60, 30);
  for (let dx = 18; dx < 76; dx += 10) put('#fff3f7', dx, 39, 6, 6);
  for (const dx of [24, 66]) {
    put('#c9a6ee', dx + 1, 51, 4, 2);
    put('#c9a6ee', dx, 53, 6, 9);
  }
  put('#ffd96a', 40, 52, 16, 22);
  put('#ffd96a', 43, 48, 10, 4);
  put('#7c3f7c', 42, 54, 12, 20);
  put('#7c3f7c', 45, 51, 6, 3);
  put('#ffd96a', 51, 64, 2, 2);
}

function drawLantern(ctx, x, y) {
  rect(ctx, '#c9a6c0', x + 4, y + 11, 9, 3);
  rect(ctx, '#d9a83c', x + 7, y + 3, 3, 9);
  rect(ctx, '#ffd96a', x + 5, y - 1, 7, 7);
  rect(ctx, '#fff6c4', x + 7, y + 1, 3, 3);
  rect(ctx, '#f0589a', x + 5, y - 3, 7, 2);
}

function drawSignpost(ctx, x, y) {
  rect(ctx, '#9b6b6b', x + 6, y + 6, 4, 9);
  rect(ctx, '#ffd54f', x - 2, y - 4, 20, 12);
  rect(ctx, '#fff0f5', x, y - 2, 16, 8);
  rect(ctx, '#e8508f', x + 6, y - 1, 2, 2);
  rect(ctx, '#e8508f', x + 9, y - 1, 2, 2);
  rect(ctx, '#e8508f', x + 6, y + 1, 5, 1);
  rect(ctx, '#e8508f', x + 7, y + 2, 3, 1);
  rect(ctx, '#e8508f', x + 8, y + 3, 1, 1);
}

function drawPrincess(ctx, x, y, gown, light, hair) {
  const put = (color, dx, dy, w, h) => rect(ctx, color, x + dx, y + dy, w, h);
  put(hair, 3, -1, 10, 10);
  put(hair, 2, 3, 2, 8);
  put(hair, 12, 3, 2, 8);
  put('#fbd2b4', 5, 1, 6, 6);
  put('#46283c', 6, 3, 1, 2);
  put('#46283c', 9, 3, 1, 2);
  put('#e8609a', 7, 6, 2, 1);
  put('#ffd54f', 5, -2, 6, 2);
  for (const dx of [5, 7, 10]) put('#ffd54f', dx, -4, 1, 2);
  put(light, 3, 7, 3, 3);
  put(light, 10, 7, 3, 3);
  put(gown, 5, 7, 6, 4);
  put('#ffd54f', 5, 10, 6, 1);
  put(gown, 4, 11, 8, 2);
  put(gown, 2, 13, 12, 2);
  put(gown, 1, 15, 14, 1);
  put(light, 6, 11, 4, 5);
}

function drawSlime(ctx, x, y, color) {
  const put = (c, dx, dy, w, h) => rect(ctx, c, x + dx, y + dy, w, h);
  put(color, 5, 5, 6, 1);
  put(color, 3, 6, 10, 2);
  put(color, 2, 8, 12, 5);
  put('#ffffff', 4, 7, 2, 1);
  put('#46283c', 5, 9, 2, 2);
  put('#46283c', 10, 9, 2, 2);
  put('#f0589a', 3, 11, 2, 1);
  put('#f0589a', 12, 11, 1, 1);
  put('#ffd54f', 5, 3, 6, 2);
  for (const dx of [5, 7, 10]) put('#ffd54f', dx, 1, 1, 2);
}

// Gambar kecil yang sama dipakai untuk layar duel dan layar login.
export function spriteURL(kind) {
  const canvas = document.createElement('canvas');
  canvas.width = 16;
  canvas.height = 20;
  const ctx = canvas.getContext('2d');
  if (kind === 'slime') drawSlime(ctx, 0, 2, '#d9bcff');
  else drawPrincess(ctx, 0, 4, '#ee5598', '#ffb0d0', '#f7c95c');
  return canvas.toDataURL();
}

const slimeFills = ['', '#d9bcff', '#a9e0fb', '#ffe494'];

function drawActor(ctx, actor, time) {
  const x = actor.x * TILE;
  const y = actor.y * TILE;
  const slime = actor.sprite === 'moss-monster';
  const bob = slime && (Math.floor(time / 220) + actor.id) % 5 === 0 ? 1 : 0;
  rect(ctx, '#46283c33', x + 2, y + 13, 12, 3);
  if (slime) drawSlime(ctx, x, y - bob, slimeFills[actor.id]);
  else if (actor.sprite === 'trainer') drawPrincess(ctx, x, y, '#8672d8', '#cbbaf8', '#6e4034');
  else drawPrincess(ctx, x, y, '#ee5598', '#ffb0d0', '#f7c95c');
}

// Hiasan cuaca digambar di koordinat layar, bukan koordinat peta.
function drawWeather(ctx, weather, time) {
  if (weather === 0) {
    const bands = ['#ff98b0', '#ffc88c', '#fff0a0', '#b4e6aa', '#a0c8fa', '#c8aaf0'];
    bands.forEach((color, band) => {
      for (let step = 0; step <= 60; step++) {
        const angle = Math.PI / 2 * step / 60;
        const radius = 46 - band * 2;
        rect(ctx, `${color}99`, Math.round(radius * Math.cos(angle)), Math.round(radius * Math.sin(angle)), 2, 2);
      }
    });
  }
  if (weather === 1) rect(ctx, '#8a5fc044', 0, 0, WIDTH, HEIGHT);
  if (weather === 2) rect(ctx, '#3b2a7055', 0, 0, WIDTH, HEIGHT);
  const count = weather === 2 ? 40 : 14;
  for (let i = 0; i < count; i++) {
    const fall = weather === 2 ? time / 25 : time / 120;
    const x = (i * 67 + 13) % WIDTH;
    const y = Math.floor((i * 41 + fall) % HEIGHT);
    const color = i % 3 ? '#ffffff' : '#ffd54f';
    rect(ctx, color, x, y, 1, 3);
    rect(ctx, color, x - 1, y + 1, 3, 1);
  }
}

function cameraOffset(tile, anchor, viewport, mapTiles) {
  return Math.min(Math.max(tile * TILE + TILE / 2 - anchor, 0), mapTiles * TILE - viewport);
}

export class Courtyard {
  constructor(canvas) {
    canvas.width = WIDTH;
    canvas.height = HEIGHT;
    this.ctx = canvas.getContext('2d');
    this.ctx.imageSmoothingEnabled = false;
    this.player = { x: SPAWN[0], y: SPAWN[1], sprite: 'adventurer' };
    this.weather = 0;
  }

  // Move by whole tiles, stopping at the first obstacle. Diagonals need both side tiles clear.
  move(dx, dy) {
    if (!Number.isSafeInteger(dx) || !Number.isSafeInteger(dy)) return false;
    const steps = Math.max(Math.abs(dx), Math.abs(dy));
    const startX = this.player.x;
    const startY = this.player.y;
    for (let step = 1; step <= steps; step++) {
      const x = startX + Math.sign(dx) * Math.round(step * Math.abs(dx) / steps);
      const y = startY + Math.sign(dy) * Math.round(step * Math.abs(dy) / steps);
      const prevX = this.player.x;
      const prevY = this.player.y;
      if (!canEnter(x, y) || (x !== prevX && y !== prevY &&
          (!canEnter(x, prevY) || !canEnter(prevX, y)))) break;
      this.player.x = x;
      this.player.y = y;
    }
    return this.player.x !== startX || this.player.y !== startY;
  }

  nearSignpost() {
    const { x, y } = this.player;
    return Math.abs(SIGNPOST.x - x) + Math.abs(SIGNPOST.y - y) === 1;
  }

  nearby() {
    const { x, y } = this.player;
    const id = encounters.findIndex(npc => Math.abs(npc.x - x) + Math.abs(npc.y - y) === 1);
    return id === -1 ? null : id;
  }

  // Player coordinates use tiles. Camera coordinates are pixels in the map.
  state() {
    const { x, y } = this.player;
    return {
      x, y,
      cameraX: cameraOffset(x, WIDTH / 2, WIDTH, COLUMNS),
      cameraY: cameraOffset(y, 112, HEIGHT, ROWS),
    };
  }

  draw(timeMs = 0) {
    const ctx = this.ctx;
    const { cameraX, cameraY } = this.state();
    const time = Number.isFinite(timeMs) ? Math.max(0, timeMs) : 0;
    ctx.save();
    ctx.translate(-cameraX, -cameraY);
    const right = cameraX + WIDTH;
    const bottom = cameraY + HEIGHT;
    for (let y = Math.floor(cameraY / TILE); y < Math.ceil(bottom / TILE); y++) {
      for (let x = Math.floor(cameraX / TILE); x < Math.ceil(right / TILE); x++) {
        drawGround(ctx, x, y, time);
      }
    }

    // Sort at the feet so walking north of a tree hides the player behind its crown.
    const visible = scenery.filter(prop => prop.type === 'tower' || (
      prop.x * TILE >= cameraX - 24 && prop.x * TILE < right + 8 &&
      prop.y * TILE >= cameraY - 16 && prop.y * TILE < bottom + 16
    ));
    visible.push({ ...this.player, type: 'actor' });
    visible.sort((a, b) => a.y - b.y);
    for (const prop of visible) {
      const x = prop.x * TILE;
      const y = prop.y * TILE;
      switch (prop.type) {
        case 'tree': drawTree(ctx, x, y, (prop.x + prop.y) % 3 === 0); break;
        case 'tower': drawTower(ctx); break;
        case 'lantern': drawLantern(ctx, x, y); break;
        case 'signpost': drawSignpost(ctx, x, y); break;
        case 'actor': drawActor(ctx, prop, time); break;
      }
    }
    ctx.restore();
    drawWeather(ctx, this.weather, time);
  }
}
