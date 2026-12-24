'use strict'
// Only the static build loads this adapter. The SQLite file lives in MEMFS
// during a call. IndexedDB commits the resulting bytes atomically.
const browserFinance=(()=>{
  const file='/finanzas.sqlite3'
  // Keep the original IndexedDB name across app renames.
  const name='cuenta-clara:'+new URL('.',location.href).pathname
  let ready,revision
  function open(){
    return new Promise((resolve,reject)=>{
      const req=indexedDB.open(name,1)
      req.onupgradeneeded=()=>req.result.createObjectStore('finance')
      req.onerror=()=>reject(req.error)
      req.onsuccess=()=>resolve(req.result)
    })
  }
  const el=id=>document.getElementById(id)
  const marker=new TextEncoder().encode('FINANZAS1')
  const encrypted=bytes=>marker.every((v,i)=>bytes[i]===v)
  let key
  function password(create){
    const dialog=el('vaultDialog'),input=el('vaultPassword'),repeat=el('vaultRepeat')
    el('vaultTitle').textContent=create?'Cifrar con al menos 12 caracteres':'Desbloquear Finanzas'
    input.autocomplete=create?'new-password':'current-password'
    input.minLength=create?12:1
    repeat.disabled=el('repeatLabel').hidden=!create
    repeat.setCustomValidity('')
    input.oninput=repeat.oninput=()=>repeat.setCustomValidity(create&&input.value!==repeat.value?'Las contraseñas no coinciden.':'')
    el('vaultCancel').onclick=()=>dialog.close()
    dialog.returnValue=''
    return new Promise((resolve,reject)=>{
      dialog.onclose=()=>{
        if(dialog.returnValue==='ok')resolve(input.value)
        else reject(Error('Operación cancelada. Recarga para volver a intentarlo.'))
        input.value=repeat.value=''
      }
      dialog.showModal()
    })
  }
  async function derive(salt){
    if(!crypto.subtle)throw Error('El cifrado requiere HTTPS o localhost.')
    const raw=new TextEncoder().encode(await password(!salt))
    const base=await crypto.subtle.importKey('raw',raw,'PBKDF2',false,['deriveKey'])
    salt??=crypto.getRandomValues(new Uint8Array(16))
    const secret=await crypto.subtle.deriveKey({name:'PBKDF2',hash:'SHA-256',iterations:600000,salt},
      base,{name:'AES-GCM',length:256},false,['encrypt','decrypt'])
    return {salt,secret}
  }
  async function seal(bytes,{salt,secret}){
    const iv=crypto.getRandomValues(new Uint8Array(12))
    const cipher=await crypto.subtle.encrypt({name:'AES-GCM',iv},secret,bytes)
    return new Uint8Array(await new Blob([marker,salt,iv,cipher]).arrayBuffer())
  }
  async function unseal(bytes,{secret}){
    const offset=marker.length+16
    const iv=bytes.slice(offset,offset+12)
    try{
      return new Uint8Array(await crypto.subtle.decrypt({name:'AES-GCM',iv},secret,bytes.slice(offset+12)))
    }catch{throw Error('Contraseña incorrecta o copia dañada. Recarga para volver a intentarlo.')}
  }
  const stale='La base cambió en otra pestaña. Recarga antes de guardar.'
  // Web Crypto awaits close IndexedDB transactions. Compare versions again inside the write.
  function storage(db,expected,bytes){
    return new Promise((resolve,reject)=>{
      const tx=db.transaction('finance',bytes?'readwrite':'readonly')
      const store=tx.objectStore('finance')
      const get=store.get('current')
      tx.onabort=()=>reject(tx.error||Error('No se pudo guardar en IndexedDB.'))
      tx.oncomplete=()=>resolve(get.result)
      get.onsuccess=()=>{
        if(!bytes)return
        if((get.result?.version??0)!==expected){
          reject(Error(stale))
          tx.abort()
        }else store.put({version:expected+1,bytes},'current')
      }
    })
  }
  async function request(body,backup,mode){
    if(window.self!==window.top)throw Error('Abre Finanzas fuera del marco.')
    ready??=Promise.all([open(),createFinance()])
    const [db,engine]=await ready
    const saved=await storage(db)
    const version=saved?.version??0
    if(backup&&saved)throw Error('Solo puedes importar en un navegador sin datos.')
    if(revision!==version&&(revision!==undefined||body||backup||mode))throw Error(stale)
    let bytes=backup??saved?.bytes??new Uint8Array()
    let next=key
    if(encrypted(bytes)){
      next??=await derive(bytes.slice(marker.length,marker.length+16))
      bytes=await unseal(bytes,next)
    }
    if(backup&&new TextDecoder().decode(bytes.subarray(0,16))!=='SQLite format 3\0')throw Error('Selecciona una copia de Finanzas.')
    if(mode==='toggle')next=next?null:await derive()
    const fs=engine.FS
    fs.writeFile(file,bytes)
    const result=engine.ccall('finance_api','string',['string','string'],['/',body?.toString()??''])
    if(result.startsWith('!'))throw Error(result.slice(1))
    const data=JSON.parse(result)
    if(body||backup||mode){
      bytes=fs.readFile(file)
      if(next)bytes=await seal(bytes,next)
      if(mode==='download')return bytes
      await storage(db,version,bytes)
      revision=version+1
    }else revision=version
    key=next
    el('importDatabase').disabled=revision>0
    el('lockDatabase').hidden=!key
    el('encryptDatabase').disabled=el('exportDatabase').disabled=false
    el('encryptDatabase').textContent=key?'Desactivar cifrado':'Cifrar datos y copias'
    el('exportDatabase').textContent=key?'Descargar copia cifrada':'Descargar copia SQLite'
    return data
  }
  const status=el('storageStatus')
  el('lockDatabase').onclick=()=>location.reload()
  el('encryptDatabase').onclick=async()=>{
    if(key&&!confirm('¿Guardar la base y las próximas copias sin cifrar?'))return
    try{
      await request(null,null,'toggle')
      status.textContent=key?'Cifrado activo. Las copias anteriores no cambian.':'Cifrado desactivado.'
    }catch(error){status.textContent=error.message}
  }
  document.getElementById('exportDatabase').onclick=async()=>{
    try{
      const bytes=await request(null,null,'download')
      const link=document.createElement('a')
      link.download=encrypted(bytes)?'finanzas.finanzas':'finanzas.sqlite3'
      link.href=URL.createObjectURL(new Blob([bytes]))
      link.click()
      setTimeout(()=>URL.revokeObjectURL(link.href),30000)
    }catch(error){status.textContent=error.message}
  }
  document.getElementById('importDatabase').onchange=async({target})=>{
    const copy=target.files[0]
    if(!copy)return
    try{
      const bytes=new Uint8Array(await copy.arrayBuffer())
      await request(null,bytes)
      location.reload()
    }catch(error){status.textContent=error.message}
    finally{target.value=''}
  }
  return {request:body=>request(body)}
})()
