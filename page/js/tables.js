// Draws the examples, charts and tables of the page from content.js.
import { ACCURACY, CHARTS, COMPARISON, EXAMPLES, ISSUES, OPTIONS, Status } from './content.js';
import { byId, create } from './dom.js';
import { translatePage } from './i18n.js';

const STATUS_CLASS = {
  [Status.DONE]: 'state done',
  [Status.PARTIAL]: 'state partial',
  [Status.OPEN]: 'state open',
};

// onPick(keys, whether guessing is on) is called when the user clicks an example
export function renderExamples(onPick) {
  const createExample = (keys, result, guessMarks) => {
    const button = create(
      'button',
      {},
      create('kbd', { textContent: keys.trim().replace('^', '[Shift] ') }),
      create('i', { textContent: result }),
    );
    button.onclick = () => onPick(keys, guessMarks);
    return button;
  };
  const cards = EXAMPLES.map(({ title, text, guessMarks = false, examples }) =>
    create(
      'div',
      {},
      create('h3', { textContent: title }),
      create('p', { textContent: text }),
      create(
        'div',
        { className: 'examples' },
        ...examples.map(([keys, result]) => createExample(keys, result, guessMarks)),
      ),
    ),
  );
  byId('examples').append(...cards);
}

function renderCharts() {
  const createBar = ({ name, value, label, ours }, max) => {
    const line = create('i');
    line.style.setProperty('--width', `${(100 * value) / max}%`);
    return create(
      'div',
      { className: ours ? 'bar ours' : 'bar' },
      create('span', { textContent: name }),
      create('strong', { textContent: label }),
      line,
    );
  };
  const charts = CHARTS.map(({ title, max, bars }) =>
    create(
      'div',
      {},
      create('h3', { textContent: title }),
      ...bars.map(bar => createBar(bar, max)),
    ),
  );
  byId('charts').append(...charts);
}

// Narrow screens hide the header row, so each cell carries the name of its column
function createTable(id) {
  const table = byId(id);
  const labels = [...table.tHead.rows[0].cells].map(cell => cell.textContent);
  return {
    render(rows, decorate = () => {}) {
      const lines = rows.map((row, rowIndex) => {
        const cells = row.map((text, column) => {
          const cell = create('td', { textContent: text, className: column === 0 ? 'name' : '' });
          cell.dataset.label = labels[column];
          return cell;
        });
        decorate(cells, rowIndex);
        return create('tr', {}, ...cells);
      });
      table.tBodies[0].replaceChildren(...lines);
    },
  };
}

function renderIssues() {
  const table = createTable('table-issues');
  let filter = null;

  const createCounter = status => {
    const count = ISSUES.filter(issue => issue.status === status).length;
    const button = create(
      'button',
      { 'aria-pressed': filter === status },
      create('strong', { textContent: count }),
      create('span', { textContent: status }),
    );
    button.onclick = () => {
      filter = filter === status ? null : status;
      update();
    };
    return button;
  };

  const update = () => {
    const shown = ISSUES.filter(({ status }) => !filter || status === filter);
    table.render(
      shown.map(({ issue, status, answer }) => [issue, status, answer]),
      (cells, row) => {
        cells[0].style.whiteSpace = 'normal';
        cells[1].className = STATUS_CLASS[shown[row].status];
      },
    );
    byId('issue-counts').replaceChildren(...Object.values(Status).map(createCounter));
    translatePage();
  };
  update();
}

export function renderTables() {
  const best = STATUS_CLASS[Status.DONE];
  renderCharts();
  createTable('table-accuracy').render(ACCURACY);
  createTable('table-comparison').render(
    COMPARISON.map(({ cells }) => cells),
    (cells, row) => COMPARISON[row].best.forEach(column => (cells[column].className = best)),
  );
  createTable('table-options').render(OPTIONS, (cells, row) => {
    if (OPTIONS[row][0] === 'Vilex') cells.at(-1).className = best;
  });
  renderIssues();
}
