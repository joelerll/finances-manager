// Run the Pages adapter with Web Crypto and an in-memory IndexedDB/SQLite stand-in.
const assert=require('node:assert/strict')
const vm=require('node:vm')
const source=require('node:fs').readFileSync('web/pages.js','utf8')
const plain=new TextEncoder().encode('SQLite format 3\0test')
let saved,pass='prueba ficticia',race=false
function openPage(){
  const elements={}
  const el=id=>elements[id]??={}
  el("vaultRepeat").setCustomValidity=()=>{}
  el('vaultDialog').showModal=function(){
    el('vaultPassword').value=pass
    this.returnValue='ok'
    this.onclose()
  }
  const db={transaction(_,mode){
    const get={}
    const tx={objectStore:()=>({get:()=>get,put:value=>{saved=value}}),abort:()=>tx.onabort()}
    queueMicrotask(()=>{
      if(race&&mode==='readwrite')saved.version++
      get.result=saved
      get.onsuccess()
      tx.oncomplete()
    })
    return tx
  }}
  const indexedDB={open(){
    const req={result:db}
    queueMicrotask(()=>req.onsuccess())
    return req
  }}
  const createFinance=()=>({
    FS:{writeFile:(_,bytes)=>{if(bytes.length)assert.deepEqual(bytes,plain)},readFile:()=>plain},
    ccall:()=>'{}'
  })
  return vm.runInNewContext(source.replace('return {request:body=>request(body)}','return request')+'\nbrowserFinance',{
    URL,window:{},document:{getElementById:el},location:{href:'https://example.org/'},
    crypto:require('node:crypto').webcrypto,Blob,Uint8Array,TextDecoder,TextEncoder,indexedDB,createFinance
  })
}
async function test(){
  const app=openPage()
  await app()
  await app('save')
  assert.deepEqual(saved.bytes,plain)
  await app(null,null,'toggle')
  const initial=saved
  assert(!Buffer.from(initial.bytes).includes(plain))
  const backup=await app(null,null,'download')
  assert.notDeepEqual(backup,initial.bytes)
  pass='otra contraseña'
  await assert.rejects(openPage()(),/incorrecta/)
  assert.equal(saved,initial)
  pass='prueba ficticia'
  const fresh=openPage()
  await fresh()
  race=true
  await assert.rejects(fresh('save'),/otra pestaña/)
  race=false
  assert.equal(saved,initial)
  saved=undefined
  const restore=openPage()
  await restore()
  const damaged=backup.slice()
  damaged[damaged.length-1]^=1
  await assert.rejects(restore(null,damaged),/dañada/)
  assert.equal(saved,undefined)
  await restore(null,backup)
  assert.notDeepEqual(saved.bytes,plain)
  await restore(null,null,'toggle')
  assert.deepEqual(saved.bytes,plain)
  console.log('Cifrado, bloqueo, restauración y concurrencia verificados')
}
test().catch(error=>{console.error(error);process.exitCode=1})
