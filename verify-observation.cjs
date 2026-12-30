const assert=require('node:assert/strict')
const {PublicKey,Connection}=require('@solana/web3.js')
const codec=require('bs58')
const decode=s=>Buffer.from((codec.default||codec).decode(s))
const e=require('./devnet.json')
const sig='2fwvTuXyYQF7W1zSxAsDNcCGnhwtEwMKMNY6mZCRsihHA9fjQC8YStJX2tsx6xZYGTLHTHGRNbMkhzZAgJqYYPVB'
const dbc='dbcij3LWUppWqq96dh6gJWwBifmcGfLSB5D4DuSMaqN'
const sol='So11111111111111111111111111111111111111112'
function verify({tx,accounts}){
 const [record,pool]=accounts.value
 assert(record.owner===e.program&&!record.executable&&record.data[0]===e.dataBase64)
 const r=Buffer.from(record.data[0],'base64'),p=Buffer.from(pool.data[0],'base64')
 assert(pool.owner===dbc&&!pool.executable&&p.length===424&&p[305]<=1&&p[370]===1)
 assert.equal(p.subarray(0,8).join(','),'213,224,5,209,98,69,119,92')
 assert.equal(PublicKey.findProgramAddressSync([Buffer.from('launch'),decode(e.mint)],new PublicKey(e.program))[0].toBase58(),e.record)
 for(const [k,i,j] of [['mint',42,136],['creator',10,104],['config',74,72],['pool',106,null]]){
  assert(decode(e[k]).equals(r.subarray(i,i+32)))
  if(j)assert(decode(e[k]).equals(p.subarray(j,j+32)))
 }
 assert(tx.slot<=e.slot&&accounts.context.slot>=e.slot&&tx.meta.err===null&&tx.transaction.signatures[0]===sig)
 const m=tx.transaction.message
 assert(m.accountKeys.some(k=>k.signer&&k.pubkey===e.creator))
 const ix=m.instructions.filter(x=>x.programId===dbc)
 assert.equal(ix.length,2)
 const [a,b]=ix.map(x=>x.accounts),d=decode(ix[1].data)
 assert.equal(decode(ix[0].data).subarray(0,8).join(','),'169,118,51,78,145,110,220,155')
 assert.equal(d.subarray(0,8).join(','),'248,198,158,145,225,117,135,200')
 assert.deepEqual([a[0],a[2],a[3],a[4],a[5],b[1],b[2],b[7],b[8],b[9]],[e.config,e.creator,e.mint,sol,e.pool,e.config,e.pool,e.mint,sol,e.creator])
 assert(d.length===24&&d.readBigUInt64LE(8)===r.readBigUInt64LE(146)&&String(d.readBigUInt64LE(8))===e.declaredBuyLamports)
 const index=m.accountKeys.findIndex(k=>k.pubkey===b[4])
 function amount(rows,required){
  const x=rows.find(v=>v.accountIndex===index)
  if(!required&&!x)return 0n
  assert(x&&x.owner===e.creator&&x.mint===e.mint)
  return BigInt(x.uiTokenAmount.amount)
 }
 const net=amount(tx.meta.postTokenBalances,true)-amount(tx.meta.preTokenBalances,false)
 assert(net>0n&&net>=d.readBigUInt64LE(16))
 assert(!(r[170]&&!p[305]))
 return {input:e.declaredBuyLamports,net:String(net),registered:r[170],observed:p[305],slot:accounts.context.slot}
}
async function live(){
 const c=new Connection('https://api.devnet.solana.com','finalized')
 assert.equal(await c.getGenesisHash(),'EtWTRABZaYq6iMfeYKouRu166VU2xqa1wcaWoxPkrZBG')
 const tx=await c.getParsedTransaction(sig,{maxSupportedTransactionVersion:0,commitment:'finalized'})
 const accounts=await c.getMultipleAccountsInfoAndContext([e.record,e.pool].map(k=>new PublicKey(k)),'finalized')
 accounts.value=accounts.value.map(x=>({...x,data:[x.data.toString('base64')]}))
 return verify(JSON.parse(JSON.stringify({tx,accounts})))
}
if(process.argv.includes('--live'))live().then(console.log).catch(()=>{console.error('Devnet check inconclusive or mismatched');process.exitCode=1})
else{
 const f=require('./tests/observation.json')
 console.log(verify(f))
 for(const mutate of [v=>v.tx.meta.err={},v=>v.tx.transaction.message.accountKeys.forEach(k=>k.signer=false),v=>v.accounts.value[1].owner=sol,v=>v.tx.meta.postTokenBalances=[],v=>v.tx.transaction.message.instructions[5].data='111']){
  const copy=structuredClone(f);mutate(copy);assert.throws(()=>verify(copy))
 }
}
