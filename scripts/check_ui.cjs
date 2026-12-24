const assert=require('assert'), fs=require('fs')
const els={}
const localStorage={getItem:key=>localStorage[key],setItem:(key,value)=>localStorage[key]=value,removeItem:key=>delete localStorage[key]}
globalThis.location={hash:'#inicio'}
function element(id){return els[id]??= {value:'',open:false,showModal(){this.open=true},close(){this.open=false},scrollIntoView(){}}}
element('favicon').href='data:image/svg+xml,default'
const document={documentElement:{dataset:{}},getElementById:element,querySelector:element,querySelectorAll:()=>[]}
Object.defineProperty(element('month'),'selectedIndex',{get(){return data.months.findIndex(m=>m.month===this.value)},set(i){this.value=data.months[i].month}})
let data={months:[],transactions:[],vatRate:1500},fields={},posted
const fetch=async (_,opts)=>{
 if(opts.body) {
   posted=Object.fromEntries(opts.body)
   if(posted.action==='month'){
     const existing=data.months.find(m=>m.month===posted.month)
     if(existing)Object.assign(existing,{start:posted.start,end:posted.end})
     else data.months.push({month:posted.month,start:posted.start,end:posted.end,income:12300,budget:5000,spent:0,house:0,pending:0,balance:12300})
   }
 }
 return {ok:true,json:async()=>data}
}
const FormData=class {constructor(){return new URLSearchParams(fields)}}
const confirm=()=>true
const event={preventDefault(){}}
eval(fs.readFileSync('web/app.js','utf8')+`
;(async()=>{
 await refresh()
 assert($('month').disabled && $('editPeriod').hidden)
 location.hash='#futuros'
 showPage()
 assert(!$('future').hidden && !$('addProject').hidden && $('.period').hidden)
 $('addProject').onclick()
 fields={name:'Viaje a Canadá'}
 data.projects=[{id:1,name:'Viaje a Canadá',items:[]}]
 await $('form').onsubmit(event)
 assert.equal(posted.action,'project')
 assert($('future').innerHTML.includes('Viaje a Canadá'))
 const futureClick=(task,item)=>$('future').onclick({target:{closest:()=>({dataset:{task,item},closest:()=>({dataset:{project:'1'}})})}})
 futureClick('item')
 assert($('fields').innerHTML.includes('name="project" value="1"'))
 assert($('fields').innerHTML.includes('Añadir concepto'))
 fields=new URLSearchParams({name:'Vuelo',project:'1'})
 const parts=[{name:'Ida',amount:12000,links:['https://example.org/a','https://example.org/b']},{name:'Vuelta',amount:12025,links:[]}]
 for(const part of parts){
   fields.append('partName',part.name)
   fields.append('partAmount',String(part.amount/100))
   fields.append('partLinks',part.links.join('\\n'))
 }
 data.projects[0].items=[{id:1,name:'Vuelo',amount:24025,details:parts},{id:2,name:'<Hotel>',amount:10000}]
 await $('form').onsubmit(event)
 assert.equal(posted.action,'projection')
 assert.equal(posted.partAmount1,'12025')
 assert.equal(posted.parts,'2')
 assert.equal(posted.partLinks0,'https://example.org/a\\nhttps://example.org/b')
 assert.equal(posted.partLinks1,'')
 assert.equal(($('future').innerHTML.match(/target="_blank"/g)||[]).length,2)
 assert.throws(()=>webLink('javascript:alert(1)'))
 futureClick('item','1')
 assert.equal(($('fields').innerHTML.match(/class="part"/g)||[]).length,2)
 assert($('fields').innerHTML.includes('https://example.org/b'))
 $('editor').close()
 assert($('future').innerHTML.includes('$340.25'))
 assert($('future').innerHTML.includes('&#60;Hotel&#62;'))
 assert($('future').innerHTML.includes('Crear mes para mover gastos'))
 clearTimeout(timer)
 location.hash='#configuraciones'
 showPage()
 assert(!$('preferences').hidden && $('.period').hidden)
 assert.equal(document.title,'Finanzas')
 const logo='data:image/png;base64,AA=='
 localStorage.setItem(identityKey,JSON.stringify({name:'Mis gastos',icon:logo}))
 applyIdentity(readIdentity())
 assert.equal($('appIcon').src,logo)
 $('identityName').value='  Mi presupuesto  '
 await $('identity').onsubmit(event)
 assert.equal(document.title,'Mi presupuesto')
 assert.equal($('appName').textContent,document.title)
 assert.equal($('favicon').href,logo)
 assert.deepEqual(readIdentity(),{name:'Mi presupuesto',icon:logo})
 $('identityFile').files=[{type:'image/svg+xml',size:500}]
 await $('identity').onsubmit(event)
 assert($('identityStatus').textContent.includes('PNG'))
 assert.equal($('appIcon').src,logo)
 $('resetIdentity').onclick()
 assert.equal(document.title,'Finanzas')
 assert.equal($('appIcon').src,'data:image/svg+xml,default')
 assert.deepEqual(readIdentity(),{})
 assert.equal(document.documentElement.dataset.palette,'Menta')
 const options=$('paletteOptions')
 assert.equal((options.innerHTML.match(/name="palette"/g)||[]).length,15)
 assert.equal(document.documentElement.dataset.scheme,'light')
 assert.equal(palettes.Dark.length,5)
 for(const value of palettes.Dark){
   options.onchange({target:{value}})
   setupPalettes()
   assert.equal(document.documentElement.dataset.palette,value)
   assert.equal(document.documentElement.dataset.scheme,'dark')
 }
 options.onchange({target:{value:'Lavanda'}})
 assert.equal(document.documentElement.dataset.scheme,'light')
 options.onchange({target:{value:'Cian'}})
 assert.equal(document.documentElement.dataset.palette,'Cian')
 document.documentElement.dataset.palette=''
 setupPalettes()
 assert.equal(document.documentElement.dataset.palette,'Cian')
 assert(options.innerHTML.includes('value="Cian" checked'))
 assert.equal($('vatValue').textContent,'15 %')
 $('editVat').onclick()
 fields={vatPercent:'12.50'}
 await $('form').onsubmit(event)
 assert.equal(posted.vatRate,'1250')
 clearTimeout(timer)
 location.hash='#feriados'
 showPage()
 assert(!$('holidays').hidden && $('.period').hidden)
 $('form').elements={start:{value:''},end:{value:''}}
 $('addHoliday').onclick()
 const dates=$('form').elements
 dates.start.value='2028-02-29'
 dates.start.onchange()
 assert.equal(dates.end.value,'2028-02-29')
 fields={name:'<Local>',description:'Ciudad',start:dates.start.value,end:dates.end.value}
 data.holidays=[{id:1,...fields}]
 await $('form').onsubmit(event)
 assert.equal(posted.action,'holiday')
 assert($('holidays').innerHTML.includes('&#60;Local&#62;'))
 assert($('holidays').innerHTML.includes('29/02/2028'))
 clearTimeout(timer)
 delete $('form').elements
 location.hash='#inicio'
 showPage()
 const periodFields={month:{value:'2026-12'},start:{},end:{}}
 $('form').elements=periodFields
 $('newMonth').onclick()
 periodFields.month.onchange()
 assert.equal(periodFields.start.value,'2026-11-25')
 assert.equal(periodFields.end.value,'2026-12-24')
 assert.equal(periodFields.end.min,'2026-11-25')
 periodFields.start.value='2026-12-01'
 periodFields.start.onchange()
 periodFields.end.value='2026-12-31'
 fields={month:'2026-12',start:periodFields.start.value,end:periodFields.end.value,income:'123',budget:'50.00'}
 await $('form').onsubmit(event)
 assert.equal(posted.income,'12300')
 assert.equal(current.month,'2026-12')
 assert(!$('add').disabled)
 $('settings').onclick()
 assert($('fields').innerHTML.includes('value="2026-12-31"'))
 assert(!$('editPeriod').hidden)
 $('editPeriod').onclick()
 fields={start:'2026-11-25',end:'2026-12-24',income:'123',budget:'50.00'}
 await $('form').onsubmit(event)
 assert.equal(posted.month,'2026-12')
 assert.equal(data.months.length,1)
 assert.equal($('periodDates').textContent,'25/11/2026 – 24/12/2026')
 assert.equal($('range').textContent,$('periodDates').textContent)
 $('settings').onclick()
 assert($('fields').innerHTML.includes('value="2026-11-25"'))
 assert($('fields').innerHTML.includes('value="2026-12-24"'))
 drawBars([{date:'2026-11-25',amount:125},{date:'2026-12-24',amount:200},{date:'2026-12-25',amount:50}])
 assert.equal(($('bars').innerHTML.match(/data-day=/g)||[]).length,30)
 assert($('bars').innerHTML.includes('25 de noviembre · $1.25'))
 assert($('bars').innerHTML.includes('24 de diciembre · $2.00'))
 assert($('outsideMonth').textContent.includes('$0.50'))
 assert.equal(periodForDate('2026-11-25'),current)
 assert.equal(periodForDate('2026-12-25'),undefined)
 current.end='2026-12-20'
 $('newMonth').onclick()
 periodFields.month.value='2027-01'
 periodFields.month.onchange()
 assert.equal(periodFields.start.value,'2026-12-25')
 assert.equal(periodFields.end.value,'2027-01-24')
 Object.assign(current,{start:'2026-12-01',end:'2026-12-31'})
 delete $('form').elements
 data.months.push({...current,month:'2027-01',start:'2027-01-01',end:'2027-01-31'})
 location.hash='#futuros'
 showPage()
 const destination={month:{value:'2026-12'},date:{}}
 $('form').elements=destination
 futureClick('move','1')
 assert.equal($('title').textContent,'Mover transacción')
 assert($('fields').innerHTML.includes('value="'+(periodForDate(new Date().toLocaleDateString('sv-SE'))||current).month+'" selected'))
 destination.month.value='2027-01'
 destination.month.onchange()
 assert.equal(destination.date.min,'2027-01-01')
 assert.equal(destination.date.max,'2027-01-31')
 fields={project:'1',month:'2027-01',date:'2027-01-10'}
 await $('form').onsubmit(event)
 assert.deepEqual(posted,{...fields,action:'move-projections',id:'1'})
 assert.equal(current.month,'2027-01')
 futureClick('move')
 fields={project:'1',month:'2026-12',date:'2026-12-12'}
 await $('form').onsubmit(event)
 assert.equal(posted.id,'')
 assert.equal(current.month,'2026-12')
 clearTimeout(timer)
 delete $('form').elements
 location.hash='#inicio'
 const basic={id:1,month:'2026-12',date:'2026-11-30',category:'Viaje',name:'<img>',method:'Cash',card:'',notes:'',paid:true,amount:111}
 data.transactions.push(basic,{...basic,id:2,category:' CASA '},{...basic,id:3,paid:false})
 data.months[0].spent=111
 await refresh()
 assert.equal(current.month,'2026-12')
 assert.equal($('count').textContent,3)
 location.hash='#fijos'
 showPage()
 assert(!$('fixed').hidden && $('movimientos').hidden && !$('addFixed').hidden)
 assert($('fixed').innerHTML.includes('data-repeat="3"'))
 $('addFixed').onclick()
 assert($('fields').innerHTML.includes('name="start"'))
 assert($('fields').innerHTML.includes('name="end"'))
 assert($('fields').innerHTML.includes('name="chargeDay"'))
 fields={name:'Seguro',start:'',end:'',chargeDay:'15',amount:'5.00',notes:'',card:'',method:'',category:''}
 await $('form').onsubmit(event)
 assert.equal(posted.action,'fixed')
 assert.equal(posted.chargeDay,'15')
 assert.equal(posted.amount,'500')
 assert.equal(posted.month,'2026-12')
 clearTimeout(timer)
 data.fixed=[{id:1,name:'Seguro',amount:500,chargeDay:15,start:'2026-12-01',end:''}]
 data.transactions.push({...basic,id:4,name:'Seguro',date:'2026-12-15',fixed:1,amount:500,paid:false},
   {...basic,id:5,name:'Mesa',installment:{plan:5,number:1,term:3},amount:300,paid:true})
 await refresh()
 assert($('fixed').innerHTML.includes('$8.00'))
 assert($('stats').innerHTML.includes('Total (2)</small><b>$8.00'))
 assert($('stats').innerHTML.includes('Pendiente (1)</small><b>$5.00'))
 assert($('stats').innerHTML.includes('Pagado (1)</small><b>$3.00'))
 $('next').onclick()
 assert($('stats').innerHTML.includes('Total (0)</small><b>$0.00'))
 $('prev').onclick()
 assert($('fixed').innerHTML.includes('Cobro · 15/12/2026'))
 $('fixed').onclick({target:{closest:()=>({dataset:{charge:'1'}})}})
 assert($('fields').innerHTML.includes('value="15"'))
 fields={chargeDay:'25'}
 await $('form').onsubmit(event)
 assert.deepEqual(posted,{action:'charge-day',id:'1',chargeDay:'25'})
 clearTimeout(timer)
 assert($('fixed').innerHTML.includes('Cuota 1 de 3'))
 assert($('fixed').innerHTML.includes('data-stop="1"'))
 data.transactions.splice(3)
 data.fixed=[]
 location.hash='#inicio'
 await refresh()
 assert($('list').innerHTML.includes('&#60;img&#62;'))
 assert(!$('breakdown').innerHTML.includes('CASA'))
 assert($('stats').innerHTML.includes('Gastos del mes</span><strong>$1.11</strong>'))
 assert(!$('stats').innerHTML.includes('Saldo del mes'))
 assert.equal(($('bars').innerHTML.match(/data-day=/g)||[]).length,31)
 assert($('outsideMonth').textContent.includes('$1.11'))
 drawBars([{date:'2026-12-04',amount:150},{date:'2026-12-04',amount:45}])
 assert($('bars').innerHTML.includes('4 de diciembre · $1.95'))
 assert($('bars').innerHTML.includes('5 de diciembre · $0.00'))
 assert.equal($('outsideMonth').textContent,'')
 assert($('bars').innerHTML.includes('class="axis"'))
 assert($('breakdown').innerHTML.includes('Viaje'))
 assert($('breakdown').innerHTML.includes('Total de gastos'))
 assert(!$('stats').innerHTML.includes('Casa'))
 assert($('stats').innerHTML.includes('Sin cuentas'))
 data.catalog=[
   {kind:'account',bank:1,balance:10010},
   {kind:'account',bank:1,balance:20},
   {kind:'account',bank:2,balance:300},
   {kind:'account',bank:3,balance:null},
   {kind:'card',bank:2,limit:40000,balance:90000}
 ]
 await refresh()
 assert($('stats').innerHTML.includes('$103.30'))
 assert($('stats').innerHTML.includes('3 de 4 cuentas'))
 data.catalog[3].balance=0
 await refresh()
 assert($('stats').innerHTML.includes('4 cuentas de ahorro'))
 $('due').onclick()
 assert.equal($('count').textContent,1)
 $('next').onclick()
 assert.equal($('count').textContent,0)
 assert(!$('bars').innerHTML.includes('NaN'))
 assert($('stats').innerHTML.includes('$103.30'))
 assert($('breakdown').innerHTML.includes('Sin gastos pagados'))
 $('prev').onclick()
 $('category').value='Viaje'
 $('category').oninput()
 assert.equal($('count').textContent,2)
 $('search').value='nada'
 $('search').oninput()
 assert.equal($('count').textContent,0)
 $('add').onclick()
 assert($('fields').innerHTML.includes('id="receipt"'))
 assert($('fields').innerHTML.includes('Aplica IVA (15 %)'))
 const taxAmount={value:'1.50',dataset:{},labels:[{firstChild:{}}]}
 const vatCheck={value:'1500',checked:true}
 $('form').elements={namedItem:key=>key==='amount'?taxAmount:vatCheck}
 setupVat()
 vatCheck.onchange()
 assert.equal(taxAmount.value,'1.73')
 vatCheck.checked=false
 vatCheck.onchange()
 assert.equal(taxAmount.value,'1.50')
 vatCheck.checked=true
 vatCheck.onchange()
 setupVat({base:150,rate:1500})
 taxAmount.onfocus()
 assert.equal(taxAmount.value,'1.50')
 taxAmount.value='100'
 taxAmount.oninput()
 taxAmount.onblur()
 assert.equal(taxAmount.value,'115.00')
 fields={amount:taxAmount.value,vatRate:'1500'}
 await $('form').onsubmit(event)
 assert.equal(posted.amount,'10000')
 assert.equal(posted.vatRate,'1500')
 clearTimeout(timer)
 delete $('form').elements
 $('add').onclick()
 const receipt='Banco del Pacífico S.A. tarjeta PacifiCard TITULAR VISA XXXX. Establecimiento: TIENDA CENTRAL\\nFecha de la transacción 2026-12-14 a las 09:01\\nMonto $ 8.75.'
 const originalCatalog=catalog
 catalog=[{kind:'bank',key:1,name:'Banco del Pacífico'},{kind:'card',key:2,bank:1,name:'Visa'},{kind:'method',key:3,name:'Tarjeta'}]
 assert.deepEqual(parseReceipt(receipt),{name:'TIENDA CENTRAL',date:'2026-12-14',amount:'8.75',card:'#2',method:'Tarjeta',category:''})
 const receiptFields={}
 $('form').elements={namedItem:key=>receiptFields[key]??={value:'',dataset:{},oninput(){}}}
 $('receipt').value=receipt
 $('receipt').oninput()
 assert.equal(receiptFields.name.value,'TIENDA CENTRAL')
 assert.equal(receiptFields.amount.value,'8.75')
 assert.equal(receiptFields.month.value,'2026-12')
 assert.equal(receiptFields.card.value,'#2')
 assert.equal($('receipt').value,'')
 const peigo=['¡Genial! Tu compra fue exitosa','Detalle de tu consumo','$2.35','Fecha de la transacción:',
   '2026/12/08 10:10:00','COMERCIO DE PRUEBA','Consumo Internacional','AMEX - XXXX','Ico Cash','PeiGo'].join('\\n\\n')
 catalog.push({kind:'bank',key:5,name:'PeiGo'},{kind:'card',key:6,bank:5,name:'AMEX'})
 $('receipt').value=peigo
 $('receipt').oninput()
 assert.equal(receiptFields.name.value,'COMERCIO DE PRUEBA')
 assert.equal(receiptFields.amount.value,'2.35')
 assert.equal(receiptFields.date.value,'2026-12-08')
 assert.equal(receiptFields.card.value,'#6')
 assert.equal(receiptFields.method.value,'Tarjeta')
 assert(!parseReceipt(peigo+receipt))
 assert(!parseReceipt(peigo.replace('COMERCIO DE PRUEBA','')))
 const service=['Pago de Instituciones Educativas','$50.25','INSTITUCIÓN DE EJEMPLO',
   'Estudiante\\tPERSONA DE EJEMPLO','Tipo de Pago\\tPENSION','Cuenta del débito\\tAHO •••••••123',
   'Cargo por serv. finan.\\t$0.00','Canal\\t24online'].join('\\n \\n')
 catalog.push({kind:'bank',key:7,name:'Banco Bolivariano'},{kind:'account',key:8,bank:7,name:'Ahorros'},
   {kind:'method',key:9,name:'Transaccion'},{kind:'card',key:10,bank:7,name:'Visa'})
 $('receipt').value=service
 $('receipt').oninput()
 assert.equal(receiptFields.name.value,'INSTITUCIÓN DE EJEMPLO')
 assert.equal(receiptFields.amount.value,'50.25')
 assert.equal(receiptFields.card.value,'#8')
 assert.equal(receiptFields.method.value,'Transaccion')
 assert.equal(receiptFields.date.value,'')
 assert.equal(receiptFields.month.value,current.month)
 assert($('receiptStatus').textContent.includes('fecha'))
 assert(!parseReceipt(service+service))
 assert(!parseReceipt(service.replace('$50.25','')))
 catalog.push({kind:'account',key:11,bank:7,name:'Otra'})
 assert.equal(parseReceipt(service).card,'')
 const bankard=['CONSUMO POR INTERNET con tarjeta VISA SIGNATURE BANKARD','$80.30',
   'en BAZAR DE EJEMPLO','•••• •••• •••• •123','Identificación\\t••••','Titular\\tPERSONA DE EJEMPLO',
   'Lugar\\tCIUDAD DE PRUEBA','Fecha\\t2026-12-11 08:30:00GMT'].join('\\n \\n')
 $('receipt').value=bankard
 $('receipt').oninput()
 assert.equal(receiptFields.name.value,'BAZAR DE EJEMPLO')
 assert.equal(receiptFields.amount.value,'80.30')
 assert.equal(receiptFields.date.value,'2026-12-11')
 assert.equal(receiptFields.month.value,'2026-12')
 assert.equal(receiptFields.method.value,'Tarjeta')
 assert.equal(receiptFields.card.value,'#10')
 assert(!parseReceipt(bankard+service))
 assert(!parseReceipt(bankard.replace('12-11','02-30')))
 catalog.push({kind:'card',key:12,bank:7,name:'Visa adicional'})
 assert.equal(parseReceipt(bankard).card,'')
 delete $('form').elements
 assert.equal(parseReceipt(receipt.replace('8.75','1,234.56')).amount,'1234.56')
 assert(!parseReceipt(receipt.replace('12-14','02-30')))
 assert(!parseReceipt(receipt+receipt))
 catalog.push({kind:'card',key:4,bank:1,name:'Visa empresarial'})
 assert.equal(parseReceipt(receipt).card,'')
 catalog=originalCatalog
 fields={...basic,amount:'1.11',paid:'1'}
 delete fields.month;delete fields.id
 await $('form').onsubmit(event)
 assert.equal(posted.amount,'111')
 assert.equal(posted.id,'')
 assert.equal(posted.month,'2026-12')
 assert.equal(posted.date,'2026-11-30')
 data.catalog=[{kind:'category',key:1,name:'Viaje'},{kind:'category',key:2,name:'Salud'},
   {kind:'method',key:3,name:'Cash'},{kind:'method',key:4,name:'Débito'}]
 await refresh()
 edit(basic)
 const editor=$('fields').innerHTML
 assert(!editor.includes('id="receipt"'))
 assert(editor.includes('<select name="category"'))
 assert(editor.includes('<select name="method"'))
 assert(editor.includes('value="Viaje" selected'))
 assert(editor.includes('value="Cash" selected'))
 assert(editor.includes('>Salud</option>') && editor.includes('>Débito</option>'))
 const extra={parentElement:{hidden:true},disabled:true,focus(){this.focused=true}}
 $('form').elements={namedItem:name=>name==='new_category'?extra:null}
 const chooseNew=active=>$('fields').onchange({target:{dataset:{choice:'category'},selectedOptions:[{hasAttribute:()=>active}]}})
 chooseNew(true)
 assert(extra.focused && !extra.disabled && !extra.parentElement.hidden)
 chooseNew(false)
 assert(extra.disabled && extra.parentElement.hidden)
 delete $('form').elements
 $('category').value='Viaje'
 fields={...fields,category:'Salud',method:'Débito'}
 await $('form').onsubmit(event)
 assert.equal(posted.id,'1')
 assert.equal(posted.category,'Salud')
 assert.equal(posted.method,'Débito')
 assert.equal($('category').value,'')
 edit(basic)
 await submit(event,'delete',1)
 assert.deepEqual(posted,{action:'delete',id:'1'})
 clearTimeout(timer)
 assert(describeSplit(10000,0,3).includes('1 × $33.34 y 2 × $33.33'))
 assert(describeSplit(10000,200,6).includes('6 × $17.00'))
 edit(basic)
 assert($('fields').innerHTML.includes('12 meses'))
 fields={...fields,term:'6',fee:'2.25'}
 await $('form').onsubmit(event)
 assert.equal(posted.fee,'225')
 const due={...basic,installment:{plan:1,term:3,number:1,remaining:222,paidCount:1,principal:333,fee:0}}
 transactions=[due]
 edit(due)
 assert($('fields').innerHTML.includes('1 de 3 pagadas'))
 assert($('fields').innerHTML.includes('<select name="method"'))
 assert($('fields').innerHTML.includes('<select name="category"'))
 fields={paid:'0',category:'',new_category:' Viajes ',method:'Cash'}
 await $('form').onsubmit(event)
 assert.equal(posted.action,'payment')
 assert.equal(posted.category,'Viajes')
 assert(!('new_category' in posted))
 clearTimeout(timer)
 data.catalog=[
   {key:1,kind:'bank',name:'<Banco>'},
   {key:2,kind:'account',name:'Ahorros',bank:1},
   {key:3,kind:'card',name:'Visa',bank:1,limit:50000,cutoff:31},
   {key:4,kind:'category',name:'Salud'}
 ]
 data.expenses=[{card:3,month:'2026-12',spent:111,pending:25,date:'2026-12-31'}]
 basic.source='3'
 location.hash='#bancos'
 await refresh()
 assert($('catalog').innerHTML.includes('&#60;Banco&#62;'))
 assert($('catalog').innerHTML.includes('Ahorros'))
 edit(basic)
 for (const html of [$('fields').innerHTML,$('source').innerHTML]) {
   assert(!html.includes('value="#1"'))
   assert(html.includes('class="bankLogo"'))
   assert(html.includes('value="#2"'))
   assert(html.includes('value="#3"'))
   assert(html.includes('&#60;Banco&#62; -&#62; Ahorros'))
   assert(html.includes('&#60;Banco&#62; -&#62; Visa'))
 }
 $('editor').close()
 assert($('statements').hidden)
 location.hash='#inicio'
 showPage()
 assert(!$('statements').hidden)
 assert($('bankStatements').innerHTML.includes('&#60;Banco&#62;'))
 assert($('bankStatements').innerHTML.includes('Registrado</small>$1.11'))
 assert(!$('bankStatements').innerHTML.includes('Ahorros'))
 const actual={value:'2.30',valueAsNumber:2.30,validity:{valid:true}}
 const dueDate={value:'2027-01-05'}, settled={checked:true}
 const row={dataset:{card:'3',month:'2026-12'},elements:Object.assign([actual,dueDate,settled],{actual,dueDate,settled}),querySelector:element}
 actual.form=row
 $('statements').oninput({target:actual})
 assert.equal(element('output').textContent,'+$1.19')
 await $('statements').onsubmit({...event,target:row})
 assert.deepEqual(posted,{action:'due-payment',card:'3',month:'2026-12',amount:'230',paid:'1',date:'2027-01-05'})
 assert.equal(element('[role=status]').textContent,'Guardado')
 $('snapshot').textContent='preview'
 renderStatements()
 assert(!$('bankStatements').innerHTML.includes('<input'))
 assert($('bankStatements').innerHTML.includes('$2.30'))
 assert($('bankStatements').innerHTML.includes('05/01/2027'))
 assert($('bankStatements').innerHTML.includes('Cancelado'))
 $('snapshot').textContent=''
 actual.value=''
 await $('statements').onsubmit({...event,target:row})
 assert.equal(posted.amount,'')
 assert.equal(element('output').textContent,'—')
 assert.equal(difference(0,111),'-$1.11')
 assert.equal(difference(111,111),'Coincide')
 location.hash='#bancos'
 showPage()
 assert($('catalog').innerHTML.includes('31/12/2026'))
 assert($('catalog').innerHTML.includes('$500.00'))
 const click=dataset=>$('catalog').onclick({target:{closest:()=>({dataset})}})
 assert($('catalog').innerHTML.includes('Sin informar'))
 assert($('stats').innerHTML.includes('Sin informar'))
 click({edit:'2'})
 assert($('fields').innerHTML.includes('name="balance"'))
 fields={name:'Ahorros',bank:'1',balance:'123.45'}
 await $('form').onsubmit(event)
 assert.equal(posted.balance,'12345')
 data.catalog[1].balance=12345
 await refresh()
 assert($('catalog').innerHTML.includes('$123.45'))
 click({edit:'2'})
 assert($('fields').innerHTML.includes('value="123.45"'))
 fields.balance=''
 await $('form').onsubmit(event)
 assert.equal(posted.balance,'')
 data.catalog[1].balance=0
 await refresh()
 assert($('catalog').innerHTML.includes('Saldo actual</small><b>$0.00'))
 assert($('stats').innerHTML.includes('Saldo en bancos</span><strong>$0.00'))
 click({edit:'3'})
 assert($('fields').innerHTML.includes('name="cutoff"'))
 fields={name:'Oro',limit:'350.70',cutoff:'24',bank:'1'}
 await $('form').onsubmit(event)
 assert.deepEqual(posted,{action:'card',id:'3',name:'Oro',bank:'1',limit:'35070',cutoff:'24'})
 click({card:'3',month:'2026-12'})
 assert.equal(location.hash,'transacciones')
 assert.equal($('count').textContent,1)
 location.hash='#categorias'
 showPage()
 assert($('catalog').innerHTML.includes('Salud'))
 assert.equal($('catalog').className,'categoryView')
 const beforeCategories=data.transactions
 data.transactions=[
   {...basic,category:'Salud',method:'Efectivo',amount:444},
   {...basic,category:'Salud',method:'Efectivo',amount:23000,paid:false},
   {...basic,category:'Casa',method:'Efectivo',amount:1100,house:true},
   {...basic,category:'Salud',method:'Efectivo',amount:800,month:'2027-01'}
 ]
 data.catalog.push({key:5,kind:'category',name:'Casa',house:true},
   {key:6,kind:'method',name:'Efectivo'},{key:7,kind:'category',name:'<Sin uso>'})
 await refresh('2026-12')
 let panel=$('catalog').innerHTML
 assert(panel.includes('&#60;Sin uso&#62;'))
 assert(panel.includes('$4.44') && panel.includes('$11.00') && panel.includes('$15.44'))
 assert(!panel.includes('$230.00') && !panel.includes('$8.00'))
 click({edit:'5'})
 assert($('fields').innerHTML.includes('value="1" checked'))
 $('editor').close()
 click({edit:'6'})
 assert($('fields').innerHTML.includes('Efectivo'))
 $('editor').close()
 await refresh('2027-01')
 assert($('catalog').innerHTML.includes('$8.00'))
 assert(!$('catalog').innerHTML.includes('$15.44'))
 data.transactions=beforeCategories
 await refresh('2026-12')
 click({create:'category'})
 fields={name:'Gimnasio',house:'0'}
 await $('form').onsubmit(event)
 assert.equal(posted.action,'category')
 assert.equal(posted.name,'Gimnasio')
 clearTimeout(timer)
 const linkedBank={key:1,name:'Banco',logo:'https://example.com/logo.png'}
 editItem('bank',linkedBank)
 assert(!$('fields').innerHTML.includes(linkedBank.logo))
 assert(!bankLogo(linkedBank).includes(linkedBank.logo))
 $('snapshot').textContent='preview'
 assert(!bankLogo(linkedBank).includes('<img'))
 $('snapshot').textContent=''
 $('editor').close()
 for(const name of ['Bolivariano','Banco del Pacífico','Produbanco','PeiGo']){
   assert(!bankLogo({name}).includes('<img'))
 }
 data.home={price:80000,goal:40000,paid:20000,paidCount:1,totalCount:2,scheduled:30000,entryDue:20000,
 due:10000,additional:10000,loan:40000,rate:750,extras:0,estimates:[],paperwork:0,balance:60000,payment:300,
 afterSchedule:50000,bank:'Banco',payments:[{number:0,date:'2026-11-01',amount:20000,paid:1},
 {number:1,date:'2026-12-01',amount:10000,paid:0}]}
 data.transactions.push({...basic,house:true,paid:true,amount:10000})
 location.hash='#casa'
 await refresh()
 assert.equal($('catalog').className,'')
 assert($('homeRows').innerHTML.includes('Revisar'))
 $('homeReview').onclick()
 assert(!$('homeRows').innerHTML.includes('Reserva'))
 await $('home').onclick({target:{closest:()=>({dataset:{abono:'1'}})}})
 assert.deepEqual(posted,{id:'1',action:'house-payment',paid:'1'})
 location.hash='#anual'
 data.months=[{month:'2028-01',start:'2027-12-25',end:'2028-01-24',spent:1000,house:3000,pending:500,income:0,budget:0}]
 data.transactions=[
   {...basic,month:'2028-01',amount:1000,date:'2027-12-27'},
   {...basic,month:'2028-01',amount:3000,date:'2028-01-02',house:true},
   {...basic,month:'2028-01',amount:500,date:'2028-01-12',paid:false,fixed:1}
 ]
 data.home={payments:[{date:'2027-12-28',amount:3000,paid:0},{date:'2028-03-19',amount:2000,paid:0}]}
 data.projects=[{name:'Viaje',items:[{plannedDate:'2028-02-29',amount:9000},{amount:700}]}]
 data.fixed=[]
 await refresh('2028-01')
 assert(!$('annual').hidden && $('.period').hidden)
 assert.equal($('annualYear').value,'2028')
 assert.equal(($('annualPlot').innerHTML.match(/<button/g)||[]).length,12)
 const forecast=annualRows('2028','2028-01-01')
 assert.equal(forecast.matches,1)
 assert.equal(forecast.undated,700)
 assert.deepEqual(annualTotals(forecast.rows),{paid:4000,planned:11500,total:15500})
 assert($('annualSources').innerHTML.includes('$50.00'))
 assert($('annualSummary').innerHTML.includes('$155.00'))
 assert($('annualUndated').textContent.includes('$162.00'))
 $('annualUnit').value='week'
 $('annualUnit').onchange()
 assert($('annualPlot').innerHTML.includes('27/12/2027 – 02/01/2028'))
 assert.equal(annualSeries(forecast.rows,'2028','week','').reduce((n,b)=>n+b.total,0),15500)
 $('annualUnit').value='day'
 $('annualMonth').value='2028-02'
 $('annualMonth').onchange()
 assert.equal(($('annualPlot').innerHTML.match(/<button/g)||[]).length,29)
 assert($('annualPlot').innerHTML.includes('29/02/2028'))
 assert($('annualSummary').innerHTML.includes('$90.00'))
 $('annualMonth').value='2028-01'
 $('annualMonth').onchange()
 assert($('annualPlot').innerHTML.includes('25/12/2027'))
 assert($('annualSummary').innerHTML.includes('$45.00'))
 fixed=[{id:1,chargeDay:31,amount:500,start:'2027-12-01',end:'2028-02-29'}]
 const recurring=annualRows('2028','2028-01-01').rows.filter(r=>r.amount===500)
 assert.deepEqual(recurring.map(r=>r.date),['2028-01-12','2028-02-29'])
 assert.equal(annualRows('2027','2028-01-01').rows.length,0)
 console.log('Transacciones, cuotas, catálogos, logos, Casa y gráficas anuales verificados en DOM simulado')
})()
`)
