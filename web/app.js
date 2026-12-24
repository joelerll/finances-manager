'use strict'
const $ = id => document.getElementById(id)
const paths = {
  left:'M15 6l-6 6 6 6', right:'M9 6l6 6-6 6', plus:'M12 5v14M5 12h14',
  annual:'M3 3v18h18M7 17v-5m5 5V6m5 11V9',
  future:'M12 3a9 9 0 1 0 9 9M12 7v5l3 2M19 2v6m-3-3h6',
  repeat:'M3 10V8a3 3 0 0 1 3-3h14m-4-4 4 4-4 4M21 14v2a3 3 0 0 1-3 3H4m4-4-4 4 4 4',
  preferences:'M3 6h3m4 0h11M3 12h11m4 0h3M3 18h5m4 0h9M6 4h4v4H6zM14 10h4v4h-4zM8 16h4v4H8z',
  menu:'M3 5h18M3 12h18M3 19h18',
  overview:'M3 3h7v10H3zM14 3h7v6h-7zM3 17h7v4H3zM14 13h7v8h-7z',
  transfer:'M3 7h18l-4-4M21 17H3l4 4',
  tag:'M3 3h9l10 10-9 9L3 12zM8 7a1 1 0 1 0 0 2 1 1 0 1 0 0-2',
  bank:'M2 9l10-6 10 6H2zM5 12v6m5-6v6m4-6v6m5-6v6M2 21h20',
  house:'M2 11l10-9 10 9M5 9v12h5v-7h4v7h5V9',
  close:'M6 6l12 12M18 6L6 18',
  calendar:'M4 5h16v16H4zM8 3v4m8-4v4M4 10h16',
  search:'M17 10a7 7 0 1 1-14 0 7 7 0 1 1 14 0M15 15l6 6',
  edit:'M4 20l1-5L17 3l4 4L9 19zM14 6l4 4',
}
const icon = key => `<svg aria-hidden="true" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="${paths[key]}"/></svg>`
document.querySelectorAll('[data-icon]').forEach(el => el.outerHTML = icon(el.dataset.icon))
const escapeHTML = s => String(s).replace(/[&<>"']/g, c => '&#'+c.charCodeAt(0)+';')
const money = n => (n<0?'-':'')+'$'+(Math.abs(n)/100).toLocaleString('en-US',{minimumFractionDigits:2,maximumFractionDigits:2})
const monthName = m => new Date(m+'-01T12:00').toLocaleString('es',{month:'long'})
const capitalize = s => s[0].toUpperCase()+s.slice(1)
const options = values => values.map(v=>`<option>${escapeHTML(v)}</option>`).join('')
const distinct = (items,key) => [...new Set(items.map(t=>t[key]).filter(Boolean))].sort((a,b)=>a.localeCompare(b,'es'))
let months=[], transactions, current, entries=[], timer
const titles = {anual:'Gráficas anuales',futuros:'Gastos futuros',configuraciones:'Configuraciones',fijos:'Gastos fijos',feriados:'Feriados de Ecuador',casa:'Mi casa',inicio:'Resumen mensual',transacciones:'Transacciones',categorias:'Categorías y métodos',bancos:'Bancos'}
const nouns = {category:'categoría',method:'método de pago',bank:'banco',account:'cuenta de ahorros',card:'tarjeta'}
let catalog=[],expenses=[]
const items = kind => catalog.filter(c=>c.kind===kind)
const itemById = key => catalog.find(c=>c.key===Number(key))
const sources = () => catalog.filter(c=>['account','card'].includes(c.kind))
const sourceName = c => {
  const label=c.name+' · '+(c.kind==='card'?'Tarjeta':'Cuenta de ahorros')
  return sources().some(other=>other.key!==c.key && other.kind===c.kind && other.name===c.name)
    ? label+' · #'+c.key : label
}
const option = (v,label,selected) => `<option value="${escapeHTML(v)}" ${v===selected?'selected':''}>${escapeHTML(label)}</option>`
function sourceOptions(key,placeholder){
  const button='<button type="button"><selectedcontent></selectedcontent></button>'
  return button+option('',placeholder,key)+sources().map(c=>{
    const bank=itemById(c.bank)
    const label=bank?bank.name+' -> '+c.name:c.name
    return `<option value="#${c.key}" ${key==='#'+c.key?'selected':''}>${bank?bankLogo(bank):''}<span>${escapeHTML(label)}</span></option>`
  }).join('')
}
const editButton = c => `<button class="write" data-edit="${c.key}" aria-label="Editar ${escapeHTML(c.name)}">${icon('edit')} Editar</button>`
const addButton = (kind,bank='') => `<button class="write secondary" data-create="${kind}" data-bank="${bank}">${icon('plus')} Añadir ${nouns[kind]}</button>`
const dayMs=86400000
const isoDay=time=>new Date(time).toISOString().slice(0,10)
const calendarEnd=month=>{
  const last=new Date(month+'-01')
  last.setUTCMonth(last.getUTCMonth()+1,0)
  return isoDay(last)
}
const customPeriod=p=>p.start!==p.month+'-01'||p.end!==calendarEnd(p.month)
const includesDate=(p,date)=>p.start<=date&&date<=p.end
function periodForDate(date){
  return months.find(p=>includesDate(p,date)&&customPeriod(p))||months.find(p=>includesDate(p,date))
}
const fmtMonth = m => capitalize(monthName(m))+' '+m.slice(0,4)
const fmtDate = d => d ? d.split('-').reverse().join('/') : 'Sin configurar'
const monthOptions=selected=>months.map(m=>option(m.month,fmtMonth(m.month)+' · '+fmtDate(m.start)+' – '+fmtDate(m.end),selected)).join('')
function cardPanel(card) {
  const history = expenses.filter(e=>e.card===card.key)
  const month = history.find(e=>e.month===current?.month)
  const spent = month?.spent||0
  const cutoff = month?.date ? fmtDate(month.date) : card.cutoff ? 'Día '+card.cutoff : 'Sin configurar'
  return `<article class="credit">
    <div class="row"><div><small>Tarjeta</small><h3>${escapeHTML(card.name)}</h3></div>${editButton(card)}</div>
    <div class="metrics">
      <span>Gasto pagado<b>${money(spent)}</b></span>
      <span>Pendiente<b>${money(month?.pending||0)}</b></span>
      <span>Cupo máximo<b>${card.limit?money(card.limit):'Sin configurar'}</b></span>
      <span>Corte<b>${cutoff}</b></span>
      <span>Fecha máxima de pago<b>${month?.dueDate||month?.cardDueDate ? fmtDate(month.dueDate||month.cardDueDate) : card.dueDay ? 'Día '+card.dueDay : 'Sin configurar'}</b></span>
    </div>
    <details><summary>Gastos por mes</summary>
    ${history.map(e=>`<button class="periodExpense" data-card="${card.key}" data-month="${e.month}">
       <span>${fmtMonth(e.month)}<small>Corte · ${fmtDate(e.date)}</small></span>
       <span>${money(e.spent)}<small>${money(e.pending)} pendientes</small></span>${icon('right')}
    </button>`).join('')||'<p>Sin meses registrados</p>'}</details>
  </article>`
}
const brands={
  bolivariano:['#007c82','BB'],
  pacifico:['#003770','BP'],
  produbanco:['#006b45','★'],
  peigo:['#00777a','peiGo']
}
function bankAlias(name){
  return name.normalize('NFD').replace(/[\u0300-\u036f]/g,'').toLowerCase()
    .replace(/^banco\s+(del?\s+)?/,'').replace(/[^a-z]/g,'')
}
function bankLogo(bank){
  const alias=bankAlias(bank.name)
  const [color,mark]=Object.hasOwn(brands,alias)?brands[alias]:['#315561',bank.name.slice(0,2).toUpperCase()]
  const image=bank.logo?.startsWith('data:image/png;base64,')?`<img alt="" loading="lazy" src="${escapeHTML(bank.logo)}">`:''
  return `<span class="bankLogo" aria-hidden="true" data-mark="${escapeHTML(mark)}" style="background:${color}">${image}</span>`
}
async function loadLogo(file){
  if(!['image/png','image/jpeg','image/webp'].includes(file.type)||file.size>5000000)
    throw Error('Usa una imagen PNG, JPEG o WebP de hasta 5 MB.')
  const image=await createImageBitmap(file)
  const canvas=document.createElement('canvas')
  canvas.width=canvas.height=80
  const scale=80/Math.max(image.width,image.height)
  const w=image.width*scale,h=image.height*scale
  canvas.getContext('2d').drawImage(image,(80-w)/2,(80-h)/2,w,h)
  image.close()
  return canvas.toDataURL('image/png')
}

function difference(actual,spent){
  if(actual==null)return '—'
  const delta=actual-spent
  return delta===0?'Coincide':(delta>0?'+':'')+money(delta)
}
function renderStatements(){
  const readonly=!!$('snapshot')?.textContent
  const month=current.month
  const totals=new Map(expenses.filter(e=>e.month===month).map(e=>[e.card,e]))
  const cards=items('card')
  const banks=items('bank').filter(bank=>cards.some(c=>c.bank===bank.key))
  $('bankStatements').innerHTML=banks.map(bank=>{
    const group=cards.filter(c=>c.bank===bank.key)
    const rows=group.map(card=>{
      const {spent=0,actual,dueDate:override,cardDueDate,settled=false}=totals.get(card.key)||{}
      const dueDate=override||cardDueDate||''
      const title=escapeHTML(card.name)
      const field=readonly ? '<div><small>Real del banco</small>'+(actual==null?'Sin informar':money(actual))+'</div>'
        : `<label><small>Real (USD)</small><input type="number" name="actual" inputmode="decimal" min="0" step="0.01" placeholder="—" value="${actual==null?'':(actual/100).toFixed(2)}" aria-label="Gasto real en USD de ${title} en ${escapeHTML(bank.name)}"></label>`
      return `<form class="statement" data-card="${card.key}" data-month="${month}">
        <h3>${title}</h3>
        <div><small>Registrado</small>${money(spent)}</div>
        ${field}
        <div><small>Diferencia</small><output>${difference(actual,spent)}</output></div>
        ${readonly?'':'<button class="secondary">Guardar</button>'}
        <footer>
          ${readonly ? `<span>Fecha máxima de pago · ${fmtDate(dueDate)}</span><b>${settled?'Cancelado':'Sin cancelar'}</b>`
            : `<label><small>Fecha máxima de pago</small><input type="date" name="dueDate" value="${escapeHTML(dueDate)}"></label>
               <label><input type="checkbox" name="settled" ${settled?'checked':''}> Cancelado</label>`}
        </footer>
        <small role="status"></small>
      </form>`
    }).join('')
    return `<section><div class="row"><h3 class="bankTitle">${bankLogo(bank)}${escapeHTML(bank.name)}</h3>
      <span><small>Por pagar</small><b></b></span></div>${rows}</section>`
  }).join('')
  $('paymentNotice').textContent=''
  filterStatements()
}
function filterStatements(){
  const showAll=$('allCards').checked
  const entries=new Map(expenses.filter(e=>e.month===current.month).map(e=>[e.card,e]))
  let visible=false
  for(const bank of document.querySelectorAll('#bankStatements section')){
    let total=0
    for(const form of bank.querySelectorAll('.statement')){
      const entry=entries.get(Number(form.dataset.card))
      const due=entry&&!entry.settled?(entry.actual??entry.spent):0
      form.hidden=!showAll&&due<=0
      total+=due
    }
    bank.hidden=!showAll&&total<=0
    bank.querySelector('.row b').textContent=money(total)
    if(!bank.hidden)visible=true
  }
  $('noDebt').hidden=visible
}
$('allCards').onchange=filterStatements
$('statements').oninput=event=>{
  const input=event.target
  const form=input.form
  if(!form)return
  if(input===form.elements.actual){
    const entry=expenses.find(e=>e.card===Number(form.dataset.card)&&e.month===form.dataset.month)
    form.querySelector('output').textContent=difference(input.value && input.validity.valid ? Math.round(input.valueAsNumber*100) : null,entry.spent)
  }
  form.querySelector('[role=status]').textContent='Sin guardar'
}
$('statements').onchange=event=>{
  if(event.target.name==='settled')event.target.form.requestSubmit()
}
$('statements').onsubmit=async event=>{
  event.preventDefault()
  const form=event.target
  const {card,month}=form.dataset
  const {actual:input,settled,dueDate}=form.elements
  const amount=input.value===''?'':Math.round(input.valueAsNumber*100)
  const status=form.querySelector('[role=status]')
  for(const field of form.elements)field.disabled=true
  status.textContent='Guardando…'
  try{
    const entry=expenses.find(e=>e.card===Number(card)&&e.month===month)
    const date=dueDate.value===entry.cardDueDate&&!entry.dueDate?'':dueDate.value
    const body=new URLSearchParams({action:'due-payment',card,month,amount,date,paid:settled.checked?'1':'0'})
    await requestData(body)
    entry.actual=amount===''?null:amount
    entry.settled=settled.checked
    entry.dueDate=date
    dueDate.value=date||entry.cardDueDate||''
    input.value=amount===''?'':(amount/100).toFixed(2)
    form.querySelector('output').textContent=difference(entry.actual,entry.spent)
    status.textContent='Guardado'
    if(current?.month===month){
      filterStatements()
      $('paymentNotice').textContent=form.hidden ? itemById(card).name+(entry.settled?' · Pago cancelado':' · Sin saldo') : ''
    }
  }catch(err){
    settled.checked=settled.defaultChecked
    status.textContent=err.message
    return
  }finally{for(const field of form.elements)field.disabled=false}
  settled.defaultChecked=settled.checked
}

function bankPanel(bank){
  const children=catalog.filter(c=>c.bank===bank.key)
  const accounts=children.filter(c=>c.kind==='account')
  const cards=children.filter(c=>c.kind==='card')
  return `<section class="bank">
    <div class="row"><h2 class="bankTitle">${bankLogo(bank)}${escapeHTML(bank.name)}</h2>${editButton(bank)}</div>
    <div class="bankActions">${addButton('account',bank.key)}${addButton('card',bank.key)}</div>
    ${accounts.map(c=>`<div class="row account"><div><small>Cuenta de ahorros</small><b>${escapeHTML(c.name)}</b></div><div><small>Saldo actual</small><b>${c.balance==null?'Sin informar':money(c.balance)}</b></div>${editButton(c)}</div>`).join('')}
    ${cards.map(cardPanel).join('')}
    ${children.length?'':'<p>Sin cuentas ni tarjetas registradas.</p>'}
  </section>`
}
// Keep unused catalog entries editable and include unassigned payments in both totals.
function paymentGroups(kind, paid){
  const rows = new Map(items(kind).map(item=>[item.name,{...item,count:0,amount:0}]))
  for(const tx of paid){
    const key=tx[kind]||''
    if(!rows.has(key)){
      rows.set(key,{name:key||(kind==='category'?'Sin categoría asignada':'Sin método asignado'),
        house:tx.house,count:0,amount:0})
    }
    const row=rows.get(key)
    row.amount+=tx.amount
    row.count++
  }
  return [...rows.values()].sort((a,b)=>b.amount-a.amount||a.name.localeCompare(b.name,'es'))
}

function categoryPanel(){
  const paid=entries.filter(tx=>tx.paid)
  const categories=paymentGroups('category',paid)
  const methods=paymentGroups('method',paid)
  const total=paid.reduce((sum,tx)=>sum+tx.amount,0)
  const payments=n=>n===1?'1 pago':n+' pagos'
  const share=amount=>total?100*amount/total:0
  const editControl=item=>item.key?`<button type="button" class="write ledgerEdit" data-edit="${item.key}"
    title="Editar ${escapeHTML(item.name)}" aria-label="Editar ${escapeHTML(item.name)}">${icon('edit')}</button>`:''
  const groups=[false,true].map(house=>{
    const rows=categories.filter(c=>Boolean(c.house)===house)
    if(!rows.length)return ''
    const sum=rows.reduce((s,c)=>s+c.amount,0)
    return `<div class="ledgerGroup">
      <h3><span>${house?'Casa':'Gastos'}</span><span>${money(sum)}</span></h3>
      <ul>${rows.map(c=>`<li>
        <span class="ledgerName">${escapeHTML(c.name)}</span>
        <span class="ledgerTrack" aria-hidden="true"><i style="width:${share(c.amount)}%"></i></span>
        <span class="ledgerCount">${payments(c.count)}</span>
        <span class="ledgerValue">${money(c.amount)}</span>
        ${editControl(c)}
      </li>`).join('')}</ul>
    </div>`
  }).join('')
  return `<section class="ledger" aria-labelledby="ledgerTitle">
    <div class="ledgerHead"><h2 id="ledgerTitle">Categorías</h2>
      <button class="write ledgerAdd" data-create="category">${icon('plus')} Nueva categoría</button>
    </div>
    ${groups||'<p>Aún no hay categorías</p>'}
    <div class="ledgerClose"><span>Total pagado</span><span>${money(total)}</span></div>
  </section>
  <section class="tenders" aria-labelledby="methodsTitle">
    <div class="ledgerHead"><h2 id="methodsTitle">Métodos de pago</h2></div>
    <div class="paidSummary"><strong>${money(total)}</strong>
      <span>${current?payments(paid.length)+' en '+monthName(current.month)+' de '+current.month.slice(0,4):'Sin pagos registrados'}</span>
    </div>
    <div class="methodChart" aria-hidden="true">${methods.filter(m=>m.amount).map(m=>
      `<i style="flex-grow:${m.amount}"></i>`).join('')}</div>
    <ul>${methods.map(m=>`<li>
      <span class="ledgerName">${escapeHTML(m.name)}<small>${payments(m.count)}</small></span>
      <span class="ledgerValue">${money(m.amount)}</span>${editControl(m)}
    </li>`).join('')}</ul>
    ${methods.length?'':'<p>Aún no hay métodos de pago</p>'}
    <button class="write methodAdd" data-create="method">${icon('plus')} Añadir método de pago</button>
  </section>`
}

function editClassification(kind,item){
  const isCategory=kind==='category'
  const group=isCategory?`<fieldset><legend>Grupo del resumen</legend>
    <div class="groupChoice">${['Gastos','Casa'].map((name,index)=>`
      <label><input type="radio" name="house" value="${index}" ${Boolean(item.house)===Boolean(index)?'checked':''}>
      ${name}</label>`).join('')}</div>
    <small>Casa se contabiliza por separado del presupuesto de gastos</small>
  </fieldset>`:''
  const title=item.key?'Editar '+nouns[kind]:(isCategory?'Nueva categoría':'Nuevo método de pago')
  openDialog(title,input('name','Nombre',item.name,'required autofocus class="wide"')+group,undefined,'classification')
  $('form').onsubmit=event=>submit(event,kind,item.key)
}

let home, homeFilter='all'
const homeLine = (label,value) => `<div class="homeLine"><span>${escapeHTML(label)}</span><b>${escapeHTML(value)}</b></div>`
function matchingExpense(p){
  return !p.paid && transactions.some(t=>t.paid && t.house && t.month===(periodForDate(p.date)?.month||p.date.slice(0,7)) && t.amount===p.amount)
}
function drawPayments(){
  const rows=home.payments.filter(p=>homeFilter==='all'||(homeFilter==='review'?matchingExpense(p):String(p.paid)===homeFilter))
  $('homeRows').innerHTML=rows.map(p=>`<div class="homePayment">
    <div><b>${p.number?'Abono '+p.number:'Reserva'}</b><small>${fmtDate(p.date)}</small></div>
    <b>${money(p.amount)}</b>
    <span class="${p.paid?'paid':'pending'}">${p.paid?'Pagado':'Pendiente'}</span>
    <button type="button" data-abono="${p.number}" class="write">${p.paid?'Marcar pendiente':'Marcar pagado'}</button>
    ${p.note?`<small>${escapeHTML(p.note)}</small>`:''}
    ${matchingExpense(p)?'<small class="review">Revisar · En Transacciones figura un pago de Casa por el mismo monto y mes.</small>':''}
  </div>`).join('')||'<p>Sin pagos para este filtro.</p>'
}
function showHome(){
  const h=home
  if(!h){
    $('home').innerHTML='<section><h2>Plan de vivienda</h2><p>Para cargar tu calendario desde Excel ejecuta <code>cargo run -- importar-casa *.xlsx</code> en el proyecto.</p></section>'
    return
  }
  const review=h.payments.filter(matchingExpense).length
  const next=h.payments.find(p=>!p.paid)
  const extraRows=h.estimates.filter(e=>e.kind==='extra')
  const excluded=h.estimates.filter(e=>e.kind==='outside')
  const purchases=h.estimates.filter(e=>e.kind==='future')
  const metrics=[
    ['Abonado',h.paid,h.paidCount+' de '+h.totalCount+' pagos, incluida la reserva'],
    ['Falta para la entrada',h.entryDue,'Meta de '+money(h.goal)],
    ['Saldo de la vivienda',h.balance,'Vivienda de '+money(h.price)],
    ['Próximo abono',next?.amount||0,next?fmtDate(next.date):'Calendario completado']
  ]
  $('home').innerHTML=`
   <div class="homeMetrics">${metrics.map(([label,value,detail])=>`<section>${label}<strong>${money(value)}</strong><small>${detail}</small></section>`).join('')}</div>
   <div class="homeColumns">
    <div>
      <section class="entry"><div class="row"><h2>Progreso de la entrada</h2><b>${h.goal?(100*h.paid/h.goal).toFixed(1)+'%':'—'}</b></div>
        <progress aria-label="Entrada pagada" value="${h.paid}" max="${h.goal||1}"></progress>
        ${homeLine('Abonos programados por pagar',money(h.due))}
        ${homeLine('Aporte adicional para la entrada',money(h.additional))}
        ${homeLine('Total pendiente de entrada',money(h.entryDue))}
      </section>
      <section><div class="row"><h2>Calendario de pagos</h2><select aria-label="Filtrar abonos" id="homeFilter">
        ${option('all','Todos',homeFilter)}${option('0','Pendientes',homeFilter)}${option('1','Pagados',homeFilter)}${option('review','Revisar ('+review+')',homeFilter)}
      </select></div>
      <p>Los cambios en este calendario solo afectan al plan de vivienda.</p>
      ${review?`<button id="homeReview" class="review">Revisar coincidencias con pagos mensuales (${review})</button>`:''}
      <div id="homeRows"></div></section>
    </div>
    <aside>
      <section><h2>Financiamiento estimado</h2>
       ${homeLine('Precio de la vivienda',money(h.price))}
       ${homeLine('Reserva y abonos programados',money(h.scheduled))}
       ${homeLine('Saldo al terminar los abonos',money(h.afterSchedule))}
       ${homeLine('Préstamo tras completar la entrada',money(h.loan))}
       ${homeLine('Banco',h.bank)}
       ${homeLine('Interés indicado',(h.rate/100).toFixed(2)+'%')}
       ${homeLine('Cuota posible',money(h.payment))}
       <p>Estimaciones de la hoja Casa. La cuota es el valor registrado en el Excel.</p>
      </section>
      <section><h2>Gastos adicionales</h2>
       ${homeLine('Papeleo',money(h.paperwork))}
       ${homeLine('Extras estimados en Excel',money(h.extras))}
       <details><summary>Ver desglose</summary>
       ${extraRows.map(e=>homeLine(e.name+(e.note?' · '+e.note:''),e.amount==null?'Sin estimar':money(e.amount))).join('')}
       ${excluded.map(e=>homeLine(e.name+' · fuera del subtotal',money(e.amount))).join('')}
       </details>
      </section>
      ${purchases.length?`<section><h2>Compras previstas</h2>${purchases.map(e=>homeLine(fmtMonth(e.note.slice(0,7)),e.name)).join('')}</section>`:''}
    </aside>
   </div>`
  $('homeFilter').onchange=e=>{homeFilter=e.target.value;drawPayments()}
  if(review)$('homeReview').onclick=()=>{homeFilter=$('homeFilter').value='review';drawPayments()}
  drawPayments()
}
$('home').onclick=async event=>{
  const button=event.target.closest('[data-abono]')
  if(!button||button.disabled)return
  const id=button.dataset.abono
  const p=home.payments.find(row=>String(row.number)===id)
  button.disabled=true
  try{
    const body=new URLSearchParams({action:'house-payment',id,paid:p.paid?'0':'1'})
    home=(await requestData(body)).home
    showHome()
  }catch(err){button.disabled=false;$('error').textContent=err.message}
}

let projects=[]
const projectedTotal=p=>p.items.reduce((sum,t)=>sum+t.amount,0)
function webLink(text){
  const url=new URL(text)
  if(!/^https?:\/\//i.test(text)||!['http:','https:'].includes(url.protocol)||url.username||url.password)
    throw Error('Enlace inválido')
  return url.href
}
function projectionDetails(t){
  return (t.details||[]).map(part=>{
    const links=part.links.map(text=>{
      try{
        const href=webLink(text)
        return `<a href="${escapeHTML(href)}" target="_blank" rel="noopener noreferrer">${escapeHTML(text)} ↗</a>`
      }catch{return ''}
    }).join('')
    const label=part.name?`<span>${escapeHTML(part.name)} · ${money(part.amount)}</span>`:''
    return label||links?`<div class="partDetail">${label}${links}</div>`:''
  }).join('')
}
function partFields(part={}){
  return `<fieldset class="part">
    ${input('partName','Concepto',part.name,'placeholder="Ej. Hospedaje"')}
    ${usd('partAmount','Monto',part.amount)}
    <label>Enlaces opcionales, uno por línea<textarea rows="2" name="partLinks" placeholder="https://…">${escapeHTML((part.links||[]).join('\n'))}</textarea></label>
    <button type="button" data-remove-part>Quitar concepto</button>
  </fieldset>`
}
function updateParts(){
  const amounts=document.querySelectorAll('#parts [name="partAmount"]')
  document.querySelectorAll('#parts [name="partName"]').forEach(field=>field.required=amounts.length>1)
  const total=Array.from(amounts).reduce((sum,input)=>sum+Math.round(Number(input.value)*100),0)
  $('partsTotal').textContent='Total previsto · '+money(total)
}
function encodeParts(body){
  const amounts=body.getAll('partAmount')
  const names=body.getAll('partName')
  const links=body.getAll('partLinks')
  body.set('parts',amounts.length)
  amounts.forEach((amount,i)=>{
    body.set('partName'+i,names[i].trim())
    body.set('partAmount'+i,Math.round(Number(amount)*100))
    try{
      const urls=links[i].split(/\r?\n/).map(s=>s.trim()).filter(Boolean).map(webLink)
      body.set('partLinks'+i,urls.join('\n'))
    }catch{throw Error('Revisa los enlaces del concepto '+(i+1)+'. Usa una dirección HTTP o HTTPS por línea, sin credenciales.')}
  })
  for(const key of ['partName','partAmount','partLinks'])body.delete(key)
}
function showFuture(){
  $('future').innerHTML=projects.map(p=>`
    <section data-project="${p.id}">
      <div class="row"><h2>${escapeHTML(p.name)}</h2>
        <button class="write" data-task="project">${icon('edit')} Editar proyecto</button></div>
      <div class="row forecastTotal"><span>${p.items.length===1?'1 transacción':p.items.length+' transacciones'}</span>
        <strong>${money(projectedTotal(p))}</strong></div>
      ${p.items.map(t=>`<article>
        <div><h3>${escapeHTML(t.name)}</h3><small>${[t.category,t.method,itemById(t.source)?.name,t.notes,t.plannedDate&&fmtDate(t.plannedDate)].filter(Boolean).map(escapeHTML).join(' · ')}</small>${projectionDetails(t)}</div>
        <b>${money(t.amount)}</b>
        <div class="fixedActions write">
          <button data-task="item" data-item="${t.id}">${icon('edit')} Editar</button>
          ${months.length?`<button data-task="move" data-item="${t.id}">Mover al mes ${icon('right')}</button>`:''}
        </div>
      </article>`).join('')}
      <div class="fixedActions write">
        <button class="secondary" data-task="item">${icon('plus')} Añadir transacción</button>
        ${!p.items.length?'':months.length?`<button data-task="move">Mover todo al mes ${icon('right')}</button>`:'<button data-task="month">Crear mes para mover gastos</button>'}
      </div>
    </section>`).join('')||'<section><h2>Sin proyectos</h2><p>Crea un proyecto para agrupar gastos previstos. Solo se contarán en el presupuesto cuando los muevas a un mes.</p></section>'
}
function editProject(p={}){
  openDialog(p.id?'Editar proyecto':'Nuevo proyecto',input('name','Nombre del proyecto',p.name,
    'required autofocus class="wide" placeholder="Ej. Viaje a Canadá"'),p.id)
  $('form').onsubmit=e=>submit(e,'project',p.id)
  $('remove').onclick=e=>{
    if(confirm('¿Eliminar el proyecto y todas sus proyecciones? Los movimientos ya trasladados se conservarán.'))submit(e,'delete-project',p.id)
  }
}
const projectField=p=>`<input type="hidden" name="project" value="${p.id}">`
function editProjection(p,t={}){
  openDialog(t.id?'Editar proyección':'Añadir transacción',projectField(p)+
    `<p class="hint">${escapeHTML(p.name)}</p>`+
    input('name','Nombre de la transacción',t.name,'required autofocus class="wide"')+
    `<div id="parts">${(t.details?.length?t.details:[{amount:t.amount}]).map(partFields).join('')}</div>
     <div class="row partFooter"><button id="addPart" class="secondary" type="button">${icon('plus')} Añadir concepto</button>
     <output id="partsTotal"></output></div>`+
    input('plannedDate','Fecha prevista (opcional)',t.plannedDate||'','type="date" class="wide"')+
    transactionChoices(t)+sourceField(t.source?'#'+t.source:'')+input('notes','Notas',t.notes,'class="wide"'),t.id)
  const parts=$('parts')
  $('addPart').onclick=()=>{
    parts.insertAdjacentHTML('beforeend',partFields())
    updateParts()
    parts.lastElementChild.querySelector('input').focus()
  }
  parts.onclick=e=>{
    if(!e.target.closest('[data-remove-part]'))return
    e.target.closest('.part').remove()
    updateParts()
  }
  parts.oninput=updateParts
  updateParts()
  $('form').onsubmit=e=>submit(e,'projection',t.id)
  $('remove').onclick=e=>{
    if(confirm('¿Eliminar esta proyección?'))submit(e,'delete-projection',t.id)
  }
}
function moveProjections(p,t){
  const today=new Date().toLocaleDateString('sv-SE')
  const target=periodForDate(today)||current
  openDialog(t?'Mover transacción':'Mover proyecto',projectField(p)+
    `<p class="hint">${escapeHTML(t?.name||p.name)} · ${money(t?.amount??projectedTotal(p))}. ${t?'Se registrará como pendiente.':'Todas las transacciones pasarán a pendientes con la fecha elegida.'}</p>
    <label>Mes contable<select class="wide" name="month">${monthOptions(target.month)}</select></label>`+
    input('date','Fecha','','type="date" class="wide" required'))
  const {month,date}=$('form').elements
  month.onchange=()=>{
    const period=months.find(m=>m.month===month.value)
    date.min=period.start
    date.max=period.end
    date.value=includesDate(period,today)?today:period.start
  }
  month.onchange()
  $('form').onsubmit=e=>submit(e,'move-projections',t?.id)
}
$('addProject').onclick=()=>editProject()
$('future').onclick=e=>{
  const button=e.target.closest('[data-task]')
  if(!button)return
  const p=projects.find(p=>p.id===Number(button.closest('[data-project]').dataset.project))
  const t=p.items.find(t=>t.id===Number(button.dataset.item))
  switch(button.dataset.task){
    case 'project':return editProject(p)
    case 'item':return editProjection(p,t)
    case 'move':return moveProjections(p,t)
    case 'month':return editMonth(true)
  }
}

let holidays=[]
function showHolidays(){
  $('holidays').innerHTML=holidays.map(h=>{
    const dates=h.start===h.end?fmtDate(h.start):fmtDate(h.start)+' – '+fmtDate(h.end)
    return `<article>
      <span>${dates}</span>
      <div><h2>${escapeHTML(h.name)}</h2><p>${escapeHTML(h.description)}</p></div>
      <button class="write" data-holiday="${h.id}" aria-label="Editar ${escapeHTML(h.name)}">${icon('edit')} Editar</button>
    </article>`
  }).join('')||'<p>Aún no hay feriados registrados.</p>'
}
function editHoliday(h={}){
  openDialog(h.id?'Editar feriado':'Añadir feriado',
    input('name','Nombre',h.name,'required autofocus class="wide"')+
    input('description','Descripción',h.description,'required class="wide"')+
    input('start','Fecha de inicio',h.start,'type="date" required')+
    input('end','Fecha de fin',h.end,'type="date" required'),h.id)
  const {start,end}=$('form').elements
  end.min=start.value
  start.onchange=()=>{
    if(!end.value||end.value===end.min)end.value=start.value
    end.min=start.value
  }
  $('form').onsubmit=e=>submit(e,'holiday',h.id)
  $('remove').onclick=e=>{
    if(confirm('¿Eliminar este feriado?'))submit(e,'delete-holiday',h.id)
  }
}
$('addHoliday').onclick=()=>editHoliday()
$('holidays').onclick=e=>{
  const button=e.target.closest('[data-holiday]')
  if(button)editHoliday(holidays.find(h=>h.id===Number(button.dataset.holiday)))
}

let fixed=[]
const fixedRange=f=>'Día '+f.chargeDay+' · Desde '+fmtDate(f.start)+' · '+(f.end?'Hasta '+fmtDate(f.end):'Sin fecha de fin')
function monthlyFixed(){
  const monthly=entries.filter(t=>t.fixed||t.installment)
  const total=monthly.reduce((sum,t)=>sum+t.amount,0)
  return {monthly,total}
}
function fixedSummary(){
  const {monthly,total}=monthlyFixed()
  const paid=monthly.filter(t=>t.paid)
  const paidAmount=paid.reduce((sum,t)=>sum+t.amount,0)
  return `<div class="fixedSummary">
    <a href="#fijos">Gastos fijos del mes ${icon('right')}</a>
    <div><small>Total (${monthly.length})</small><b>${money(total)}</b></div>
    <div><small>Pendiente (${monthly.length-paid.length})</small><b>${money(total-paidAmount)}</b></div>
    <div><small>Pagado (${paid.length})</small><b>${money(paidAmount)}</b></div>
  </div>`
}
function showFixed(){
  const {monthly,total}=monthlyFixed()
  const pending=entries.filter(t=>!t.fixed&&!t.installment&&!t.paid)
  const other=fixed.filter(f=>!monthly.some(t=>t.fixed===f.id))
  const actions=f=>`<button class="write" data-charge="${f.id}">Cambiar día</button><button class="write" data-stop="${f.id}" aria-label="Eliminar repetición de ${escapeHTML(f.name)}">Eliminar repetición</button>`
  const line=t=>{
    const f=fixed.find(f=>f.id===t.fixed)
    const label=f?'Cobro · '+fmtDate(t.date):t.installment?`Cuota ${t.installment.number} de ${t.installment.term}`:fmtDate(t.date)
    return `<article>
      <div><h3>${escapeHTML(t.name)}</h3><small>${label}</small>${f?`<small>${fixedRange(f)}</small>`:''}</div>
      <div><b>${money(t.amount)}</b><small>${t.paid?'Pagado':'Pendiente'}</small></div>
      <div class="fixedActions">
        <button class="write secondary" data-movement="${t.id}">${t.installment?'Ver cuotas':'Editar'}</button>
        ${f?actions(f):t.installment?'':`<button class="write" data-repeat="${t.id}">Repetir cada mes</button>`}
      </div></article>`
  }
  $('fixed').innerHTML=`<section>
    <div class="row"><h2>Mensuales y diferidos</h2><strong>${money(total)}</strong></div>
    ${monthly.map(line).join('')||'<p class="hint">No hay gastos fijos ni cuotas en este mes.</p>'}
  </section>
  ${pending.length?`<section><h2>Pendientes sin repetición</h2>
    <p class="hint">Puedes convertir un movimiento en gasto fijo sin duplicarlo este mes. Para eliminarlo, abre Editar.</p>
    ${pending.map(line).join('')}</section>`:''}
  ${other.length?`<section><details><summary>Otras repeticiones (${other.length})</summary>
    ${other.map(f=>`<article><div><h3>${escapeHTML(f.name)}</h3><small>${fixedRange(f)}</small></div><b>${money(f.amount)}</b><div class="fixedActions">${actions(f)}</div></article>`).join('')}
    </details></section>`:''}`
}
const sourceField=(key='')=>`<label>Cuenta de ahorros o tarjeta<select class="wide" name="card">${sourceOptions(key,'Sin asociar')}</select></label>`
const chargeField=day=>input('chargeDay','Día de cobro del mes',day,'type="number" min="1" max="31" required placeholder="1 a 31"')
function newFixed(t){
  const month=current?.month||new Date().toLocaleDateString('sv-SE').slice(0,7)
  const schedule=chargeField(t?Number(t.date.slice(8)):'')+
    input('end','Fecha de fin (opcional)','','type="date"')+
    '<small class="hint">Si el día no existe, se cobra el último día del mes.</small>'
  openDialog(t?'Repetir cada mes':'Añadir gasto fijo',t?
    `<p class="hint">${escapeHTML(t.name)} · ${money(t.amount)} al mes desde ${fmtMonth(month)}. El movimiento actual será el primero.</p>`+schedule:
    input('name','Nombre','','required autofocus class="wide"')+usd('amount','Monto')+
    vatField()+input('start','Fecha de inicio (opcional)','','type="date"')+schedule+
    `<small class="hint">Sin inicio, se usa el ${fmtDate(current?.start||month+'-01')}. Sin fin, se repite cada mes.</small>`+
    transactionChoices({})+sourceField()+input('notes','Notas','','class="wide"'))
  if(!t)setupVat()
  $('form').onsubmit=e=>submit(e,t?'repeat':'fixed',t?.id,month)
}
$('addFixed').onclick=()=>newFixed()
$('fixed').onclick=e=>{
  const button=e.target.closest('button')
  if(!button)return
  const {movement,repeat,stop,charge}=button.dataset
  if(charge){
    const f=fixed.find(f=>f.id===Number(charge))
    openDialog('Cambiar día de cobro',chargeField(f.chargeDay)+
      `<p class="hint">${escapeHTML(f.name)} · ${fixedRange(f)}</p>
       <small class="hint">Se ajustarán los cobros pendientes y futuros. Se quitarán los pendientes que queden fuera del período. Los pagos realizados conservarán su fecha.</small>`)
    $('form').onsubmit=event=>submit(event,'charge-day',charge)
  }else if(stop){
    const f=fixed.find(f=>f.id===Number(stop))
    if(confirm(`¿Eliminar la repetición de ${f.name}? Se quitarán sus pendientes desde ${fmtMonth(current.month)}. Se conservan los pagos y los meses anteriores.`))
      submit(e,'stop-fixed',stop,current.month)
  }else{
    const t=entries.find(t=>t.id===Number(movement||repeat))
    if(repeat)newFixed(t)
    else edit(t)
  }
}

const browserMode=document.documentElement.dataset.storage==='browser'
if(browserMode)$('browserStorage').hidden=false
const preferencePrefix=browserMode?new URL('.',location.href).pathname:''
const identityKey=preferencePrefix+'dashboard.identity'
const defaultIcon=$('favicon').href
function applyIdentity({name,icon}={}){
  const title=typeof name==='string'&&name.trim()?name.trim().slice(0,40):'Finanzas'
  const image=typeof icon==='string'&&icon.startsWith('data:image/png;base64,')?icon:defaultIcon
  document.title=$('appName').textContent=$('identityName').value=title
  $('favicon').href=$('appIcon').src=$('iconPreview').src=image
  $('identityFile').value=''
}
function readIdentity(){
  try{return JSON.parse(localStorage.getItem(identityKey))||{}}catch{return {}}
}
applyIdentity(readIdentity())
function saveIdentity(value){
  try{
    if(value)localStorage.setItem(identityKey,JSON.stringify(value))
    else localStorage.removeItem(identityKey)
  }catch{
    $('identityStatus').textContent='No se pudo guardar la preferencia en este navegador.'
    return
  }
  applyIdentity(value)
  $('identityStatus').textContent=value?'Cambios guardados.':'Nombre e icono originales restaurados.'
}
$('identity').onsubmit=async event=>{
  event.preventDefault()
  const name=$('identityName').value.trim()
  if(!name){
    $('identityStatus').textContent='Escribe un nombre para la aplicación.'
    return
  }
  const file=$('identityFile').files?.[0]
  $('saveIdentity').disabled=$('resetIdentity').disabled=true
  try{
    const icon=file?await loadLogo(file):readIdentity().icon
    saveIdentity({name,icon})
  }catch(error){$('identityStatus').textContent=error.message}
  finally{$('saveIdentity').disabled=$('resetIdentity').disabled=false}
}
$('resetIdentity').onclick=()=>saveIdentity()

const paletteKey=preferencePrefix+'dashboard.palette'
const palettes={
  'Pastel claro':['Menta','Lavanda','Cielo','Durazno','Rosa'],
  'Dark':['Grafito','Medianoche','Bosque','Ciruela','Café'],
  'Cyberpunk':['Cian','Fucsia','Lima','Ultravioleta','Ámbar']
}
function applyPalette(name){
  const root=document.documentElement.dataset
  root.palette=name
  root.scheme=palettes['Pastel claro'].includes(name)?'light':'dark'
}
function setupPalettes(){
  let selected
  try{selected=localStorage.getItem(paletteKey)}catch{}
  if(!Object.values(palettes).flat().includes(selected))selected='Menta'
  applyPalette(selected)
  $('paletteOptions').innerHTML=Object.entries(palettes).map(([group,names])=>
    `<fieldset><legend>${group}</legend>${names.map(name=>
      `<label><i data-palette="${name}" aria-hidden="true"></i>
      <input type="radio" name="palette" value="${name}" ${selected===name?'checked':''}>${name}</label>`
    ).join('')}</fieldset>`
  ).join('')
  $('paletteOptions').onchange=({target})=>{
    applyPalette(target.value)
    try{localStorage.setItem(paletteKey,target.value)}
    catch{$('paletteHint').textContent='El navegador solo permite aplicar la paleta hasta recargar la página.'}
  }
}
setupPalettes()

let vatRate=0
$('editVat').onclick=()=>{
  openDialog('Configurar IVA',input('vatPercent','IVA (%)',vatRate/100,
    'class="wide" autofocus type="number" min="0" max="100" step="0.01" required inputmode="decimal"'))
  $('form').onsubmit=e=>submit(e,'settings')
}
function vatField(vat){
  const rate=vat?.rate??vatRate
  return `<label class="vatChoice"><input type="checkbox" name="vatRate" value="${rate}" ${vat?'checked':''}> Aplica IVA (${rate/100} %)</label>`
}
function setupVat(vat,preview){
  const fields=$('form').elements
  if(!fields)return
  const check=fields.namedItem('vatRate'),amount=fields.namedItem('amount')
  const label=amount.labels[0].firstChild
  amount.dataset.base=vat?(vat.base/100).toFixed(2):amount.value
  function display(editing=false){
    const base=amount.dataset.base
    const cents=Math.round(Number(base)*100)
    let total=base
    if(check.checked && base && Number.isSafeInteger(cents)){
      const tax=(BigInt(cents)*BigInt(check.value)+5000n)/10000n
      total=((cents+Number(tax))/100).toFixed(2)
    }
    if(!editing){
      label.textContent='Monto (USD)'
      amount.value=total
    }
    preview?.(total)
  }
  check.onchange=()=>display()
  amount.onfocus=()=>{
    if(check.checked){
      label.textContent='Monto sin IVA (USD)'
      amount.value=amount.dataset.base
    }
  }
  amount.oninput=()=>{
    amount.dataset.base=amount.value
    display(document.activeElement===amount)
  }
  amount.onblur=()=>display()
}

// The transaction's accounting month takes precedence over its calendar date.
const annualMonthFor=date=>periodForDate(date)?.month||date.slice(0,7)
const monthKeys=year=>Array.from({length:12},(_,i)=>year+'-'+String(i+1).padStart(2,'0'))
function annualRows(year,today){
  const rows=transactions.filter(t=>t.month.startsWith(year+'-')).map(t=>({
    date:t.date,month:t.month,amount:t.amount,paid:t.paid,source:t.house?'Casa':'Gastos'
  }))
  // Existing periods already contain their fixed charges, including manual exceptions.
  for(const month of monthKeys(year)){
    if(months.some(p=>p.month===month)||month<today.slice(0,7))continue
    for(const rule of fixed){
      const date=month+'-'+String(Math.min(rule.chargeDay,Number(calendarEnd(month).slice(8)))).padStart(2,'0')
      if(date<today||date<rule.start||(rule.end&&date>rule.end)||periodForDate(date))continue
      rows.push({date,month,amount:rule.amount,source:rule.house?'Casa':'Gastos'})
    }
  }
  let matches=0,undated=0
  const house=rows.filter(r=>r.source==='Casa')
  for(const p of home?.payments||[]){
    const month=annualMonthFor(p.date)
    if(!month.startsWith(year+'-'))continue
    const i=house.findIndex(r=>r.month===month&&r.amount===p.amount)
    if(i<0)rows.push({date:p.date,month,amount:p.amount,paid:!!p.paid,source:'Casa'})
    else{
      const [tx]=house.splice(i,1)
      tx.paid=tx.paid||!!p.paid
      matches++
    }
  }
  for(const project of projects)for(const t of project.items){
    if(!t.plannedDate){undated+=t.amount;continue}
    const month=annualMonthFor(t.plannedDate)
    if(month.startsWith(year+'-'))rows.push({date:t.plannedDate,month,amount:t.amount,source:'Gastos futuros'})
  }
  return {rows,undated,matches}
}
function annualTotals(rows){
  let paid=0,planned=0
  for(const r of rows){
    if(r.paid)paid+=r.amount
    else planned+=r.amount
  }
  return {paid,planned,total:paid+planned}
}
function annualSeries(rows,year,unit,month){
  const bins=new Map()
  const weekly=unit==='week'
  const key=date=>weekly?isoDay(Date.parse(date)-((new Date(date).getUTCDay()+6)%7)*dayMs):date
  if(unit==='month'){
    for(const m of monthKeys(year))bins.set(m,[])
  }else{
    const p=months.find(m=>m.month===month)
    const start=p?.start||(month?month+'-01':year+'-01-01')
    const end=p?.end||(month?calendarEnd(month):year+'-12-31')
    for(let d=Date.parse(start);d<=Date.parse(end);d+=dayMs)bins.set(key(isoDay(d)),[])
  }
  for(const r of rows){
    const k=unit==='month'?r.month:key(r.date)
    if(!bins.has(k))bins.set(k,[])
    bins.get(k).push(r)
  }
  return [...bins.keys()].sort().map(k=>{
    const label=unit==='month'?fmtMonth(k):weekly?fmtDate(k)+' – '+fmtDate(isoDay(Date.parse(k)+6*dayMs)):fmtDate(k)
    return {label,short:unit==='month'?label.slice(0,3):label.slice(0,5),...annualTotals(bins.get(k))}
  })
}
function showAnnual(){
  const today=new Date().toLocaleDateString('sv-SE')
  const years=new Set([today.slice(0,4),String(Number(today.slice(0,4))+1)])
  for(const p of months)years.add(p.month.slice(0,4))
  for(const p of home?.payments||[])years.add(annualMonthFor(p.date).slice(0,4))
  for(const p of projects)for(const t of p.items)if(t.plannedDate)years.add(annualMonthFor(t.plannedDate).slice(0,4))
  for(const f of fixed)for(const date of [f.start,f.end])if(date)years.add(date.slice(0,4))
  const selected=$('annualYear').value||current?.month.slice(0,4)||today.slice(0,4)
  $('annualYear').innerHTML=[...years].sort().map(y=>option(y,y,selected)).join('')
  $('annualYear').value=years.has(selected)?selected:today.slice(0,4)
  drawAnnual()
}
function drawAnnual(){
  const year=$('annualYear').value
  const unit=$('annualUnit').value||'month'
  const today=new Date().toLocaleDateString('sv-SE')
  const picker=$('annualMonth')
  const preferred=picker.value?.slice(5)||current?.month.slice(5)||today.slice(5,7)
  const month=unit==='day'||(unit==='week'&&picker.value)?year+'-'+preferred:''
  $('annualMonthLabel').hidden=unit==='month'
  picker.innerHTML=(unit==='week'?option('','Todo el año',month):'')+monthKeys(year).map(m=>option(m,fmtMonth(m),month)).join('')
  picker.value=month
  const {rows,undated,matches}=annualRows(year,today)
  const filtered=month?rows.filter(r=>r.month===month):rows
  const {paid,planned,total}=annualTotals(filtered)
  const metric=(label,value)=>`<div><small>${label}</small><strong>${money(value)}</strong></div>`
  $('annualSummary').innerHTML=metric('Pagado',paid)+metric('Por pagar y previsto',planned)+metric('Total proyectado',total)
  $('annualHeading').textContent=month?fmtMonth(month):'Evolución de '+year
  const series=annualSeries(filtered,year,unit,month)
  const peak=series.reduce((max,b)=>Math.max(max,b.total),4)
  const stride=Math.ceil(series.length/12)
  const bars=series.map((b,i)=>{
    const detail=`${b.label} · Pagado ${money(b.paid)} · Previsto ${money(b.planned)} · Total ${money(b.total)}`
    return `<button aria-label="${detail}" title="${detail}">
      <i style="height:${100*b.planned/peak}%"></i><i style="height:${100*b.paid/peak}%"></i>
      ${i%stride===0?`<small>${b.short}</small>`:''}</button>`
  }).join('')
  const ticks=[4,3,2,1,0].map(n=>`<span style="bottom:${25*n}%">${money(Math.round(peak*n/4))}</span>`).join('')
  $('annualPlot').innerHTML=`<div class="axis" aria-hidden="true">${ticks}</div><div class="plot">${bars}</div>`
  $('annualDetail').textContent=total?'Selecciona una barra para ver el detalle.':'Sin gastos registrados en este período.'
  $('annualSources').innerHTML=['Gastos','Casa','Gastos futuros'].map(name=>{
    const s=annualTotals(filtered.filter(r=>r.source===name))
    return `<div><div class="row"><b>${name}</b><strong>${money(s.total)}</strong></div>
      <div class="annualTrack"><i style="width:${100*s.paid/(total||1)}%"></i><i style="width:${100*s.planned/(total||1)}%"></i></div>
      <small>Pagado ${money(s.paid)} · Previsto ${money(s.planned)}</small></div>`
  }).join('')
  $('annualNotes').textContent='Incluye pendientes, cuotas, gastos fijos y abonos de Casa. Los meses sin registrar se estiman por calendario.'+
    (matches?' En '+year+' se contaron una sola vez las coincidencias de Casa por mes e importe ('+matches+').':'')
  $('annualUndated').hidden=!undated
  $('annualUndated').textContent='Gastos futuros sin fecha: '+money(undated)+'. Si los incluyes en '+year+', el total anual sería '+money(annualTotals(rows).total+undated)+'.'
}
for(const id of ['annualYear','annualMonth','annualUnit'])$(id).onchange=drawAnnual
$('annualPlot').onclick=$('annualPlot').onfocusin=event=>{
  const bar=event.target.closest('button')
  if(!bar)return
  $('annualPlot').querySelector('.selected')?.classList.remove('selected')
  bar.classList.add('selected')
  $('annualDetail').textContent=bar.getAttribute('aria-label')
}

function showPage(){
  const hash=globalThis.location?.hash?.slice(1)
  const page=Object.hasOwn(titles,hash)?hash:hash==='movimientos'?'transacciones':'inicio'
  const managing=page==='bancos'||page==='categorias'
  $('pageTitle').textContent=titles[page]+($('snapshot')?.textContent?' · Solo lectura':'')
  $('stats').hidden=page!=='inicio'
  document.querySelector('.charts').hidden=page!=='inicio'||!current
  $('statements').hidden=page!=='inicio'||!current
  const isFixed=page==='fijos'
  $('fixed').hidden=$('addFixed').hidden=!isFixed
  if(isFixed)showFixed()
  const isHome=page==='casa'
  $('home').hidden=!isHome
  const isHoliday=page==='feriados'
  $('holidays').hidden=$('addHoliday').hidden=!isHoliday
  if(isHoliday)showHolidays()
  const settings=page==='configuraciones'
  $('preferences').hidden=!settings
  $('vatValue').textContent=vatRate/100+' %'
  const isFuture=page==='futuros'
  $('future').hidden=$('addProject').hidden=!isFuture
  if(isFuture)showFuture()
  const annual=page==='anual'
  $('annual').hidden=!annual
  if(annual)showAnnual()
  const independent=isHome||isHoliday||settings||isFuture||annual
  document.querySelector('.period').hidden=independent
  if(!current)$('error').textContent=independent||isFixed?'':'Crea tu primer mes con el botón + del calendario.'
  if(isHome)showHome()
  $('movimientos').hidden=managing||isFixed||independent||!current
  $('add').hidden=managing||isFixed||independent
  $('catalog').hidden=!managing
  $('addBank').hidden=page!=='bancos'
  document.querySelectorAll('nav a').forEach(a=>{
    const active=a.hash==='#'+page
    a.classList.toggle('active',active)
    if(active)a.setAttribute('aria-current','page')
    else a.removeAttribute('aria-current')
  })
  $('catalog').className=page==='categorias'?'categoryView':''
  if(page==='categorias') $('catalog').innerHTML=categoryPanel()
  if(page==='bancos') $('catalog').innerHTML=items('bank').map(bankPanel).join('')||'<section>Agrega un banco para registrar cuentas de ahorros y tarjetas.</section>'
}
const menu=$('menu')
menu.onclick=()=>menu.setAttribute('aria-expanded',menu.getAttribute('aria-expanded')!=='true')
$('navigation').onclick=event=>{
  if(event.target.closest('a')){
    menu.setAttribute('aria-expanded','false')
    $('pageTitle').focus()
    window.scrollTo(0,0)
  }
}
globalThis.addEventListener?.('hashchange',showPage)
function editItem(kind,item={},bank=item.bank){
  if(kind==='category'||kind==='method')return editClassification(kind,item)
  const logoField=kind==='bank'?`
    <label>Subir logo local<input class="wide" id="logoFile" type="file" accept="image/png,image/jpeg,image/webp"></label>
    ${item.logo?'<label>Restaurar distintivo local<input type="checkbox" name="resetLogo"></label>':''}`:''
  const needsBank=kind==='account'||kind==='card'
  const bankField=needsBank?`<label>Banco<select class="wide" name="bank" required>${items('bank').map(b=>option(b.key,b.name,bank)).join('')}</select></label>`:''
  const balanceField=kind==='account'?usd('balance','Saldo actual',item.balance)+
    '<small class="hint">Saldo manual. Las transacciones no lo modifican. Déjalo vacío si aún no conoces el saldo.</small>':''
  const cardFields=kind==='card'?usd('limit','Cupo máximo',item.limit)+
     input('cutoff','Día de corte',item.cutoff??'','type="number" min="1" max="31" required')+
     input('dueDay','Fecha máxima de pago (día del mes)',item.dueDay??'',
       'class="wide" type="number" min="1" max="31" step="1" placeholder="1 a 31"')+
     '<small class="hint">Opcional. Usa 31 para el último día del mes. En Inicio puedes ajustar el vencimiento de un mes concreto.</small>':''
  openDialog((item.key?'Editar ':'Añadir ')+nouns[kind],
    input('name','Nombre',item.name,'required autofocus class="wide"')+bankField+balanceField+cardFields+logoField)
  $('form').onsubmit=e=>submit(e,kind,item.key)
}
$('addBank').onclick=()=>editItem('bank')
$('catalog').onclick=event=>{
  const data=event.target.closest('button')?.dataset
  if(!data)return
  if(data.edit){
    const item=itemById(data.edit)
    editItem(item.kind,item)
  }else if(data.create) editItem(data.create,{},Number(data.bank))
  else if(data.card){
    $('month').value=data.month
    changeMonth()
    $('source').value='#'+data.card
    renderList()
    location.hash='transacciones'
  }
}

async function requestData(body) {
  if(browserMode)return browserFinance.request(body)
  const snapshot = document.getElementById('snapshot')
  if (snapshot?.textContent) return JSON.parse(snapshot.textContent)
  const response = await fetch('/api',body?{method:'POST',body}:{cache:'no-store'})
  if (!response.ok) throw Error(await response.text())
  return response.json()
}
async function refresh(selected,data) {
  data??=await requestData()
  catalog=data.catalog||[]
  expenses=data.expenses||[]
  vatRate=data.vatRate??0
  fixed=data.fixed||[]
  projects=data.projects||[]
  holidays=data.holidays||[]
  home=data.home
  months = data.months
  transactions = data.transactions
  const paid = new Set(transactions.filter(t=>t.paid).map(t=>t.month))
  const today=new Date().toLocaleDateString('sv-SE')
  const initial = months.find(p=>includesDate(p,today)&&customPeriod(p)) || months.findLast(m=>paid.has(m.month)) || months[0]
  $('editPeriod').hidden=!initial||!!$('snapshot')?.textContent
  if (!initial){
    current=undefined
    $('stats').innerHTML=savingsCard()
    $('prev').disabled=$('next').disabled=$('month').disabled=true
    document.querySelector('.charts').hidden=$('movimientos').hidden=true
    showPage()
    return
  }
  $('month').disabled=false
  document.querySelector('.charts').hidden=$('movimientos').hidden=false
  $('month').innerHTML = months.map(({month:m})=>`<option value="${m}">${capitalize(monthName(m))} ${m.slice(0,4)}</option>`).join('')
  $('month').value = selected || initial.month
  $('error').textContent = ''
  render()
  $('add').disabled=false
}
function savingsCard(){
  const accounts=items('account')
  const known=accounts.filter(account=>account.balance!=null)
  const total=known.reduce((sum,account)=>sum+account.balance,0)
  const amount=known.length?money(total):accounts.length?'Sin informar':'Sin cuentas'
  let detail=accounts.length===1?'1 cuenta de ahorro':accounts.length+' cuentas de ahorro'
  if(!known.length) detail='Ver bancos'
  else if(known.length<accounts.length) detail='Parcial · '+known.length+' de '+accounts.length+' cuentas'
  return `<section class="savings"><span>Saldo en bancos</span><strong>${amount}</strong>
    <a href="#bancos">${detail} ${icon('right')}</a></section>`
}

function render() {
  const index = $('month').selectedIndex
  current = months[index]
  $('periodDates').textContent=$('month').title=fmtDate(current.start)+' – '+fmtDate(current.end)
  $('prev').disabled = index===0
  $('next').disabled = index===months.length-1
  entries = transactions.filter(t=>t.month===current.month).sort((a,b)=>b.date.localeCompare(a.date)||b.id-a.id)
  const source=$('source').value
  $('source').innerHTML=sourceOptions(source,'Todas las cuentas y tarjetas')
  const category = $('category').value
  const categories = distinct(entries,'category')
  $('category').innerHTML = '<option value="">Todas las categorías</option>'+options(categories)
  if(categories.includes(category)) $('category').value = category
  const {budget,spent} = current
  const card = (key,label,footer) => `<section class="${key==='pending'?'pendingTotal':key}"><span>${label}</span><strong>${money(current[key])}</strong>${footer}</section>`
  $('stats').innerHTML =
    card('spent','Gastos del mes',budget ? `<span>${Math.round(100*spent/budget)}% de ${money(budget)}</span>` : 'Sin presupuesto')+
    card('income','Ingresos',`<button id="settings">${icon('edit')} Editar mes</button>`)+
    card('pending','Pagos pendientes',`<button id="due">Ver pendientes ${icon('right')}</button>`)+
    savingsCard()+fixedSummary()
  $('settings').onclick=$('editPeriod').onclick
  $('due').onclick = ()=>{
    resetFilters()
    $('state').value='pending'
    renderList()
    $('movimientos').scrollIntoView()
  }
  const paid=entries.filter(t=>t.paid && !(t.house??(t.category.trim().toLowerCase()==='casa')))
  drawBars(paid)
  drawCategories(paid)
  renderStatements()
  renderList()
  showPage()
}
function drawBars(paid) {
  const {start,end}=current
  $('range').textContent=fmtDate(start)+' – '+fmtDate(end)
  const first=Date.parse(start)
  const length=(Date.parse(end)-first)/dayMs+1
  const width=Math.ceil(length/62)
  const daily=Array(Math.ceil(length/width)).fill(0)
  let outside=0
  for(const t of paid){
    if(includesDate(current,t.date))daily[Math.floor((Date.parse(t.date)-first)/dayMs/width)]+=t.amount
    else outside+=t.amount
  }
  $('outsideMonth').textContent=outside?'Con fecha fuera del rango · '+money(outside):''
  const peak=Math.max(4,...daily)
  const unit=10**Math.floor(Math.log10(peak/4))
  const step=Math.ceil(peak/(4*unit))*unit
  const scale=4*step
  const ticks=[4,3,2,1,0].map(n=>{
    const label=money(step*n).replace(/\.00$/,'')
    return `<span style="bottom:${n*25}%">${label}</span>`
  }).join('')
  const bars=daily.map((amount,i)=>{
    const date=isoDay(first+i*width*dayMs)
    const day=Number(date.slice(8))
    const span=width===1?`${day} de ${monthName(date.slice(0,7))}`:
      fmtDate(date)+' – '+fmtDate(isoDay(first+Math.min(length-1,(i+1)*width-1)*dayMs))
    const detail=span+' · '+money(amount)
    const label=i===0||i===daily.length-1||(i%Math.ceil(daily.length/7)===0 && daily.length-i>3)
    return `<button aria-label="${detail}" data-day="${date}">
      <span class="flowOut" style="height:${100*amount/scale}%"></span>${label?`<small>${day}</small>`:''}</button>`
  }).join('')
  $('bars').innerHTML=`<div class="axis" aria-hidden="true">${ticks}</div><div class="plot">${bars}</div>`
  $('dayDetail').textContent=daily.some(Boolean)?'Selecciona un día para ver el gasto':'Sin gastos en estas fechas'
}
function drawCategories(paid) {
  const sorted=paymentGroups('category',paid).filter(c=>c.amount)
  if(sorted.length>5){
    sorted.push({name:'Resto',amount:sorted.splice(4).reduce((sum,c)=>sum+c.amount,0)})
  }
  const rows=sorted.map(({name,amount})=>`<li>
    <span>${escapeHTML(name)}</span><b>${money(amount)}</b>
    <div aria-hidden="true"><i style="width:${100*amount/(current.spent||1)}%"></i></div>
  </li>`).join('')
  $('breakdown').innerHTML=`${rows?'<ul>'+rows+'</ul>':'<p>Sin gastos pagados en este mes</p>'}
    <div class="closing"><span>Total de gastos</span><b>${money(current.spent)}</b></div>`
}
function renderList() {
  const query = $('search').value.trim().toLowerCase()
  const rows = entries.filter(t=>
    (!$('source').value || '#'+t.source===$('source').value) &&
    (!$('category').value || t.category===$('category').value) &&
    (!$('state').value || t.paid===($('state').value==='paid')) &&
    [t.name,t.notes,t.category,t.method,t.card,t.date,money(t.amount)].join(' ').toLowerCase().includes(query))
  $('count').textContent=rows.length
  $('empty').hidden=!!rows.length
  $('list').innerHTML=rows.map(t=>`<tr>
    <td>${escapeHTML(t.name)}${t.fixed?'<small class="quotaTag">Gasto fijo</small>':''}${t.installment?`<small class="quotaTag">Cuota ${t.installment.number}/${t.installment.term} · ${t.installment.remaining?money(t.installment.remaining)+' pendientes':'Liquidado'}</small>`:''}<small>${escapeHTML(t.notes)}</small>${projectionDetails(t)}</td>
    <td>${escapeHTML(t.date.split('-').reverse().join('/'))}</td>
    <td>${escapeHTML(t.category)}</td><td>${escapeHTML(t.method)}<small>${escapeHTML(t.source?sourceName(itemById(t.source)):'')}</small></td>
    <td><span class="${t.paid?'paid':'pending'}">${t.paid?'Pagado':'Pendiente'}</span></td>
    <td>${money(t.amount)}</td><td><button data-id="${t.id}" aria-label="Editar ${escapeHTML(t.name)}">${icon('edit')}</button></td></tr>`).join('')
}
function resetFilters(){
  for (const id of ['category','state','search','source']) $(id).value=''
}
function changeMonth(){
  resetFilters()
  render()
}
$('month').onchange = changeMonth
for(const [key,step] of [['prev',-1],['next',1]]) $(key).onclick = ()=>{
  $('month').selectedIndex+=step
  changeMonth()
}
$('bars').onmouseover=$('bars').onfocusin=$('bars').onclick=event=>{
  const button=event.target.closest('[data-day]')
  if(!button)return
  $('bars').querySelector('.selected')?.classList.remove('selected')
  button.classList.add('selected')
  $('dayDetail').textContent=button.getAttribute('aria-label')
}
for (const id of ['search','category','state','source']) $(id).oninput=renderList
const input = (key,label,value='',attrs='')=>`<label>${label}<input name="${key}" value="${escapeHTML(value)}" ${attrs}></label>`
const usd = (key,label,cents)=>input(key,label+' (USD)',cents==null?'':(cents/100).toFixed(2),
  `type="number" ${key==='balance'?'class="wide"':'required'} min="${['amount','limit'].includes(key)?'0.01':'0'}" step="0.01" inputmode="decimal"`)
function catalogChoice(key,label,value=''){
  const names=items(key).map(c=>c.name)
  if(value && !names.includes(value)) names.push(value)
  const create=key==='category'?'Nueva categoría':'Nuevo método de pago'
  const choices=names.sort((a,b)=>a.localeCompare(b,'es')).map(name=>option(name,name,value)).join('')
  return `<div class="catalogChoice">
    <label>${label}<select name="${key}" data-choice="${key}">
      ${option('',key==='category'?'Sin categoría asignada':'Sin método asignado',value)}
      ${choices}
      <option data-new value="">+ ${create}</option>
    </select></label>
    <label hidden>${create}<input name="new_${key}" required disabled autocomplete="off" placeholder="Nombre"></label>
  </div>`
}
function transactionChoices(t){
  return catalogChoice('category','Categoría',t.category)+catalogChoice('method','Método de pago',t.method)
}
$('fields').onchange=event=>{
  const select=event.target
  if(select.name==='date'&&!select.min){
    const month=$('form').elements.namedItem('month')
    const match=periodForDate(select.value)
    if(match&&month&&!month.disabled)month.value=match.month
  }
  if(!select.dataset.choice)return
  const creating=select.selectedOptions[0].hasAttribute('data-new')
  const field=$('form').elements.namedItem('new_'+select.dataset.choice)
  field.disabled=field.parentElement.hidden=!creating
  if(creating)field.focus()
}
function openDialog(title,fields,id,style=''){
  $('editor').className=style
  $('title').textContent=title
  $('fields').innerHTML=fields
  $('remove').hidden=!id
  $('problem').textContent=''
  $('editor').showModal()
}
$('editPeriod').onclick=()=>editMonth()
$('newMonth').onclick=()=>editMonth(true)
function editMonth(create=false){
  const p=create?null:current
  openDialog(create?'Crear mes':'Editar '+fmtMonth(p.month),
    (create?input('month','Mes contable','','type="month" required pattern="[0-9]{4}-[0-9]{2}" placeholder="AAAA-MM" class="wide"'):'')+
    input('start','Fecha de inicio',p?.start,'type="date" required')+
    input('end','Fecha de fin',p?.end,'type="date" required')+
    '<small class="hint">Ambas fechas se incluyen. Los movimientos del mes calendario que entren en este rango pasarán a este mes contable.</small>'+
    usd('income','Ingresos',p?.income??0)+usd('budget','Presupuesto de gastos',p?.budget??0))
  const {month,start,end}=$('form').elements
  end.min=start.value
  start.onchange=()=>{end.min=start.value}
  if(create)month.onchange=()=>{
    if(!/^\d{4}-(0[1-9]|1[0-2])$/.test(month.value))return
    const previous=isoDay(Date.parse(month.value+'-01')-dayMs).slice(0,7)
    start.value=previous+'-25'
    end.value=month.value+'-24'
    end.min=start.value
  }
  $('form').onsubmit=event=>submit(event,'month')
}
function paymentField(paid,label='Estado'){
  return `<label><span id="statusLabel">${label}</span><select name="paid" id="paid"><option value="1">Pagado</option><option value="0" ${paid===false?'selected':''}>Pendiente</option></select></label>`
}
function editPayment(t){
  const i=t.installment
  const schedule=transactions.filter(r=>r.installment?.plan===i.plan).sort((a,b)=>a.installment.number-b.installment.number)
  const canUndo=schedule.every(r=>r.installment.number===1||!r.paid)
  openDialog(`Cuota ${i.number} de ${i.term}`,`
    <div class="schedule">
      <h3>${escapeHTML(t.name)} · ${money(t.amount)}</h3>
      <p>Compra ${money(i.principal)} · Recargo ${money(i.fee)}</p>
      <div class="row"><b>${i.paidCount} de ${i.term} pagadas</b><b>${i.remaining?money(i.remaining)+' pendientes':'Liquidado'}</b></div>
      <progress max="${i.term}" value="${i.paidCount}"></progress>
      ${schedule.map(r=>`<div class="row ${r.id===t.id?'selectedDue':''}"><span>${fmtMonth(r.month)}</span><span>${money(r.amount)}</span><small>${r.paid?'Pagado':'Pendiente'}</small></div>`).join('')}
    </div>
    ${transactionChoices(t)}
    <small class="hint">La categoría y el método se aplican solo a esta cuota</small>
    ${paymentField(t.paid,'Estado de esta cuota')}
    ${canUndo?'<button type="button" id="undoPlan">Deshacer diferido</button>':''}`)
  $('form').onsubmit=e=>submit(e,'payment',t.id)
  if(canUndo) $('undoPlan').onclick=e=>{
    if(confirm('¿Restaurar la compra sin recargo en el primer mes? Se conservará el estado de la primera cuota y se retirarán las demás.')) submit(e,'undo',t.id,schedule[0].month)
  }
}
function splitFields(){
  return `<label>Diferir gasto<select name="term" id="term"><option value="1">Sin diferir</option>${[3,6,9,12].map(n=>`<option value="${n}">${n} meses</option>`).join('')}</select></label>
    <label hidden id="feeLabel">Recargo total (USD)<input type="number" name="fee" id="fee" min="0" step="0.01" placeholder="0.00" disabled></label>
    <output id="splitPreview" hidden></output>`
}
function describeSplit(amount,fee,term){
  const total=amount+fee
  if(!Number.isSafeInteger(total)||total<term||amount<=0||fee<0)return 'Revisa el monto y el recargo. Cada cuota debe ser de al menos $0.01.'
  const base=Math.floor(total/term),extra=total%term
  const parts=extra?`${extra} × ${money(base+1)} y ${term-extra} × ${money(base)}`:`${term} × ${money(base)}`
  return `Total ${money(total)} · ${parts}. La primera cuota corresponde al mes contable elegido. Las demás se crean pendientes.`
}
function setupSplit(paid){
  const term=$('term'),fee=$('fee'),preview=$('splitPreview')
  const amount=$('form').elements?.namedItem('amount')
  function update(total=amount.value){
    const active=term.value!=='1'
    fee.disabled=$('feeLabel').hidden=preview.hidden=!active
    $('statusLabel').textContent=active?'Estado de la primera cuota':'Estado'
    if(active)preview.textContent=describeSplit(Math.round(Number(total)*100),Math.round(Number(fee.value)*100),Number(term.value))
  }
  term.onchange=()=>{
    $('paid').value=term.value==='1'&&paid!==false?'1':'0'
    update()
  }
  fee.oninput=()=>update()
  return update
}
function parseCardReceipt(body){
  if(/consumo por internet con tarjeta/i.test(body)){
    const purchase=body.match(/consumo por internet con tarjeta [^$]*?\bbankard\s*\$\s*([\d,.]+)\s+en\s+(.+?)\s+[•*]{2,}/i)
    const date=body.match(/\bfecha\s*:?\s*(\d{4}-\d\d-\d\d)\b/i)?.[1]
    if(!purchase||!date)return
    return {bank:'bolivariano',name:purchase[2],date,amount:purchase[1]}
  }
  const peigo=/\bpeigo\b/i.test(body)&&/detalle de tu consumo/i.test(body)
  if(!peigo){
    if(!/banco del pac[ií]fico|pacificard/i.test(body))return
    if((body.match(/establecimiento\s*:/gi)||[]).length!==1)return
  }
  const name=peigo
    ?body.match(/\d\d:\d\d:\d\d\s+(.+?)\s+consumo\s+(?:internacional|nacional)\b/i)?.[1]
    :body.match(/establecimiento\s*:\s*(.+?)\s+fecha de la transacci[oó]n/i)?.[1]
  const date=body.match(/fecha de la transacci[oó]n\s*:?\s*(\d{4}[-/]\d\d[-/]\d\d)\b/i)?.[1].replaceAll('/','-')
  const amount=body.match(/(?:detalle de tu consumo|\bmonto)\s*:?\s*(?:USD\s*)?\$\s*([\d,.]+?)(?=\.?(?:\s|$))/i)?.[1]
  if(!name||!date||!amount)return
  return {bank:peigo?'peigo':'pacifico',name,date,amount}
}

function receiptCard(body,bank){
  const brand=body.match(/\b(visa|mastercard|amex)\b/i)?.[1].toLowerCase()
  const cards=items('card').filter(c=>bankAlias(itemById(c.bank)?.name||'')===bank)
  const matches=brand?cards.filter(c=>c.name.toLowerCase().includes(brand)):[]
  return matches.length===1?matches[0]:cards.length===1?cards[0]:null
}

function parseReceipt(text){
  const body=text.replace(/\s+/g,' ').trim()
  const markers=body.match(/cuenta del d[eé]bito\s*:?\s*AHO\b|fecha de la transacci[oó]n|consumo por internet con tarjeta/gi)
  if(markers?.length!==1)return
  let receipt
  if(/^cuenta/i.test(markers[0])){
    if(!/\b24online\b/i.test(body))return
    const payment=body.match(/\bpago de [^$]+\$\s*(\S+)\s+([^$]+?)\s+(?:estudiante|tipo de pago)\b/i)
    if(!payment||/^estudiante\b/i.test(payment[2]))return
    const accounts=items('account').filter(c=>bankAlias(itemById(c.bank)?.name||'')==='bolivariano')
    receipt={name:payment[2],date:'',amount:payment[1],card:accounts.length===1?accounts[0]:null,method:/^transacci[oó]n$/i}
  }else{
    receipt=parseCardReceipt(body)
    if(!receipt)return
    const day=new Date(receipt.date+'T00:00:00Z')
    if(!Number.isFinite(day.getTime())||day.toISOString().slice(0,10)!==receipt.date)return
    receipt.card=receiptCard(body,receipt.bank)
    receipt.method=/^tarjeta$/i
  }
  const {name,date,amount,card}=receipt
  if(!/^(?:\d{1,3}(?:,\d{3})+\.\d{2}|\d+[.,]\d{2})$/.test(amount))return
  const dollars=amount.includes('.')?amount.replaceAll(',',''):amount.replace(',','.')
  if(Number(dollars)<=0||!Number.isSafeInteger(Number(dollars.replace('.',''))))return
  const method=items('method').find(m=>receipt.method.test(m.name))
  const categories=distinct(transactions.filter(t=>t.name.trim().toLowerCase()===name.toLowerCase()),'category')
  return {name,date,amount:dollars,card:card?'#'+card.key:'',method:method?.name||'',category:categories.length===1?categories[0]:''}
}

function fillReceipt(){
  const box=$('receipt'),status=$('receiptStatus')
  if(!box.value.trim()){status.textContent='';return}
  const data=parseReceipt(box.value)
  if(!data){
    status.textContent='No se reconoció el pago. Pega un solo aviso completo del banco.'
    return
  }
  const fields=$('form').elements
  for(const [key,value] of Object.entries(data)){
    const field=fields.namedItem(key)
    field.value=value
    if(field.dataset.choice)field.dispatchEvent(new Event('change',{bubbles:true}))
  }
  fields.namedItem('amount').oninput()
  const known=periodForDate(data.date)
  fields.namedItem('month').value=known?.month||current.month
  box.value=''
  const review=[]
  if(!data.date)review.push('fecha')
  if(!known)review.push('mes contable')
  if(!data.card)review.push('cuenta o tarjeta')
  if(!data.method)review.push('método de pago')
  if(!data.category)review.push('categoría')
  status.textContent=review.length?'Antes de guardar, revisa '+review.join(', ')+'.':'Datos completados. Revisa el pago antes de guardar.'
}

function edit(t={}){
  if(t.installment)return editPayment(t)
  const today = new Date().toLocaleDateString('sv-SE')
  const date = includesDate(current,today)?today:current.start
  const receipt=t.id?'':'<label>Pegar correo del banco (opcional)<textarea class="wide" id="receipt" rows="2" autocomplete="off" spellcheck="false" placeholder="Pega el aviso de Banco Bolivariano, PeiGo o Banco del Pacífico"></textarea><small id="receiptStatus" role="status"></small></label>'
  openDialog(t.id?'Editar transacción':'Nueva transacción',receipt+
    input('name','Nombre',t.name,'required autofocus class="wide"')+
    usd('amount','Monto',t.amount)+input('date',t.fixed?'Fecha de cobro':'Fecha',t.date||date,'type="date" required')+
    vatField(t.vat)+`<label>Mes contable<select class="wide" name="month">${monthOptions(t.month||current.month)}</select></label>`+
    transactionChoices(t)+
    sourceField(t.id?'#'+t.source:$('source').value)+
    paymentField(t.paid)+(t.fixed?'<small class="hint">Los cambios o la eliminación se aplican solo a este mes.</small>':splitFields())+
    input('notes','Notas',t.notes,'class="wide"'),t.id)
  if(!t.id)$('receipt').oninput=fillReceipt
  if(t.fixed)$('form').elements.namedItem('month').disabled=true
  setupVat(t.vat,t.fixed?undefined:setupSplit(t.paid))
  $('form').onsubmit=event=>submit(event,'save',t.id)
  $('remove').onclick=event=>{
    if(confirm('¿Eliminar esta transacción de forma permanente?')) submit(event,'delete',t.id)
  }
}
$('list').onclick=event=>{
  const button=event.target.closest('button')
  if(button) edit(entries.find(t=>t.id===Number(button.dataset.id)))
}
$('add').onclick=()=>edit()
$('close').onclick=$('cancel').onclick=()=>$('editor').close()
async function submit(event,action,id='',targetMonth){
  event.preventDefault()
  if ($('save').disabled) return
  const body = ['delete','stop-fixed'].includes(action)?new URLSearchParams():new URLSearchParams(new FormData($('form')))
  for(const key of ['category','method']){
    const name='new_'+key
    if(!body.has(name))continue
    const value=body.get(name).trim()
    if(!value && action!=='undo'){
      $('problem').textContent='Escribe un nombre para '+(key==='category'?'la categoría':'el método de pago')
      return
    }
    body.set(key,value)
    body.delete(name)
  }
  if(body.get('fee')==='')body.delete('fee')
  body.set('action',action)
  if(action==='settings')body.set('vatRate',Math.round(Number(body.get('vatPercent'))*100))
  else if(body.has('vatRate'))body.set('amount',$('form').elements.namedItem('amount').dataset.base)
  if(action!=='month') body.set('id',id)
  if(action==='fixed'||action==='stop-fixed'){
    targetMonth=periodForDate(body.get('start'))?.month||body.get('start')?.slice(0,7)||targetMonth
    body.set('month',targetMonth)
  }
  if(action==='month' && body.has('month') && months.some(m=>m.month===body.get('month'))){
    $('problem').textContent='El mes ya existe. Selecciónalo para editarlo.'
    return
  }
  if(['save','month'].includes(action) && !body.has('month')) body.set('month',current.month)
  for(const key of ['income','budget','amount','limit','balance','fee']) if(body.has(key) && body.get(key)!=='') body.set(key,Math.round(Number(body.get(key))*100))
  $('save').disabled=$('remove').disabled=true
  try{
    if(action==='projection')encodeParts(body)
    if(action==='bank'){
      const file=$('logoFile').files?.[0]
      if(file)body.set('logo',await loadLogo(file))
      else if(body.has('resetLogo'))body.set('logo','')
    }
    const data=await requestData(body)
    $('editor').close()
    if(['save','payment'].includes(action) && $('category').value && $('category').value!==body.get('category')){
      $('category').value=''
    }
    if((!id && action==='save') || (body.has('month') && body.get('month')!==current?.month)) resetFilters()
    clearTimeout(timer)
    $('toast').textContent=action==='move-projections'?'Pendientes en '+fmtMonth(body.get('month')):action==='delete'?'Transacción eliminada':action==='delete-holiday'?'Feriado eliminado':'Cambios guardados'
    timer=setTimeout(()=>$('toast').textContent='',2600)
    await refresh(targetMonth||body.get('month')||current?.month,data)
  }catch(err){
    $($('editor').open?'problem':'error').textContent=err.message
  }finally{
    $('save').disabled=$('remove').disabled=false
  }
}
refresh().catch(err=>$('error').textContent=err.message)
