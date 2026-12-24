// Smoke test of the embedded dashboard and Gantt logic without a browser.
const fs = require('node:fs')
const vm = require('node:vm')
const assert = require('node:assert/strict')
const elements = {}
const createElement = () => ({
  value: '', children: [], style: {},
  append(...nodes) { this.children.push(...nodes) },
  replaceChildren(...nodes) { this.children = nodes },
  remove() {}
})
const get = id => elements[id] ??= createElement()
const document = {documentElement:{dataset:{}},
  getElementById: get, querySelector: get, querySelectorAll: () => [], createElement
}
function testSnapshot() {
  const html = fs.readFileSync(process.argv[2] || 'data/resumen.html', 'utf8')
  const nav = html.match(/<nav\b[^>]*>(.*?)<\/nav>/s)[1]
  assert.deepEqual([...nav.matchAll(/<a href="([^"]+)"><i data-icon="/g)].map(m=>m[1]),
    ['#inicio','#anual','#transacciones','#fijos','#futuros','#categorias','#bancos','#casa','#feriados','#configuraciones'])
  assert(!nav.includes('/gantt') && !html.includes('nav a:last-child'))
  get('snapshot').textContent = html.match(/id="snapshot">(.+?)<\/script>/s)[1]
  const {months, transactions, home} = JSON.parse(get('snapshot').textContent)
  const m = months.findLast(m => transactions.some(t => t.month === m.month && t.paid)) || months[0]
  assert(m, 'Se requiere una vista con al menos un mes')
  get('month').selectedIndex = months.indexOf(m)
  const script = html.match(/<script>(.+?)<\/script>/s)[1]
  const context=vm.createContext({document,location:{hash:'#inicio'}})
  vm.runInContext(script,context)
  setImmediate(() => {
    assert(!get('error').textContent, get('error').textContent)
    assert.equal(get('count').textContent, transactions.filter(t=>t.month===m.month).length)
    get('state').value = 'pending'
    get('state').oninput()
    assert.equal(get('count').textContent, transactions.filter(t=>t.month===m.month && !t.paid).length)
    for(const [index,period] of months.entries()){
      get('month').selectedIndex=index
      vm.runInContext('changeMonth()',context)
      const bars=get('bars').innerHTML
      assert(!/NaN|Infinity/.test(bars))
      const days=(Date.parse(period.end)-Date.parse(period.start))/86400000+1
      assert.equal((bars.match(/data-day=/g)||[]).length,Math.ceil(days/Math.ceil(days/62)))
      const paid=transactions.filter(t=>t.paid && !t.house && t.month===period.month)
      const total=paid.reduce((n,t)=>n+t.amount,0)
      assert.equal(total,period.spent)
      assert(get('breakdown').innerHTML.includes(vm.runInContext('money(current.spent)',context)))
      const stats=get('stats').innerHTML
      assert(!stats.includes('Saldo del mes'))
      assert.equal((stats.match(/class="spent"/g)||[]).length,1)
      assert(stats.startsWith('<section class="spent"><span>Gastos del mes</span><strong>'+vm.runInContext('money(current.spent)',context)+'</strong>'))
    }
    get('month').selectedIndex=months.indexOf(m)
    vm.runInContext('changeMonth()',context)
    console.log('Resumen verificado en',months.length,'meses')
    context.location.hash='#categorias'
    vm.runInContext('showPage()',context)
    assert.equal(get('catalog').className,'categoryView')
    const panel=get('catalog').innerHTML
    const amount=vm.runInContext('money(current.spent + current.house)',context)
    assert(panel.includes('<span>Total pagado</span><span>'+amount+'</span>'))
    assert(panel.includes('<strong>'+amount+'</strong>'))
    assert(!panel.includes('NaN'))
    console.log('Los dos desgloses de Categorías coinciden con el resumen')
    if(home) {
      context.location.hash='#casa'
      vm.runInContext('showPage()',context)
      assert(!get('home').hidden)
      assert(get('home').innerHTML.includes('Financiamiento estimado'))
      assert.equal((get('homeRows').innerHTML.match(/data-abono=/g)||[]).length,home.totalCount)
      assert.equal(home.entryDue,home.due+home.additional)
      assert.equal(home.paid+home.balance,home.price)
      console.log('Calendario y desglose de Casa correctos')
    }
    context.location.hash='#anual'
    vm.runInContext('showPage()',context)
    assert(!get('annual').hidden)
    assert.equal((get('annualPlot').innerHTML.match(/<button/g)||[]).length,12)
    assert(!/NaN|Infinity/.test(get('annualSummary').innerHTML+get('annualSources').innerHTML+get('annualPlot').innerHTML))
    console.log('Vista anual y filtro de pendientes correctos')
  })
}
function testGantt() {
  const context = vm.createContext({
    location:{protocol:'file:'}, window:{}, document, setTimeout:fn=>{context.tick=fn}
  })
  document.head = {append(node) {
    const path = 'web/' + node.src.split('?')[0]
    vm.runInContext(fs.readFileSync(path,'utf8'),context)
    node.onload()
  }}
  const html = fs.readFileSync('web/gantt.html','utf8')
  vm.runInContext(html.match(/<script>(.+?)<\/script>/s)[1], context)
  setImmediate(async () => {
    assert.equal(get('chart').children.length,6)
    await context.tick()
    assert.match(get('status').textContent,/Actualizado/)
    console.log('Gantt actualizado',get('total').textContent)
  })
}
testSnapshot()
testGantt()
