const assert = require('node:assert/strict')
const sdk = require('@meteora-ag/dynamic-bonding-curve-sdk')
const { PublicKey } = require('@solana/web3.js')
const idl = sdk.DynamicBondingCurveIdl
const offsets = {}
function size(t,p="",o=0){if(typeof t=="string")return t=="pubkey"?32:Number(t.slice(1))/8;if(t.array)return size(t.array[0])*t.array[1];let n=0;for(let f of idl.types.find(x=>x.name===t.defined.name).type.fields){if(p)offsets[p+f.name]=o+n;n+=size(f.type,p?p+f.name+".":"",o+n)}return n}
for (const [name, length, tag] of [
  ['PoolConfig',1048,[26,108,14,123,116,230,129,43]],
  ['VirtualPool',424,[213,224,5,209,98,69,119,92]]
]) {
  assert.equal(size({defined:{name}},'@',8)+8,length)
  assert.deepEqual(idl.accounts.find(a=>a.name===name).discriminator,tag)
}
for (const [key,value] of Object.entries({
  quote_mint:8,fee_claimer:40,leftover_receiver:72,pool_fees:104,
  'pool_fees.dynamic_fee':136,transfer_fee_flag:220,collect_fee_mode:232,
  token_type:237,creator_permanent_locked_liquidity_percentage:241,
  creator_trading_fee_percentage:245,migration_quote_threshold:264,
  locked_vesting_config:296,pre_migration_token_supply:344,post_migration_token_supply:352,
  enable_first_swap_with_min_fee:365,pool_creation_fee:368,sqrt_start_price:392,curve:408,
  'pool_state.config':72,'pool_state.creator':104,'pool_state.base_mint':136,
  'pool_state.is_migrated':305,'pool_state.has_swap':370
})) assert.equal(offsets['@'+key],value,key)
assert.deepEqual(idl.types.find(a=>a.name==='LiquidityDistributionConfig').type.fields.map(f=>f.name),['sqrt_price','liquidity'])
const sol = new PublicKey('So11111111111111111111111111111111111111112')
const config = new PublicKey(Buffer.alloc(32,42))
for (const byte of [1,255]) {
  const mint = new PublicKey(Buffer.alloc(32,byte))
  const seeds = [Buffer.from('pool'),config.toBuffer(),...[mint.toBuffer(),sol.toBuffer()].sort(Buffer.compare).reverse()]
  const [pool] = PublicKey.findProgramAddressSync(seeds,new PublicKey('dbcij3LWUppWqq96dh6gJWwBifmcGfLSB5D4DuSMaqN'))
  assert.ok(pool.equals(sdk.deriveDbcPoolAddress(sol,mint,config)))
}
console.log('DBC account layouts and both mint orders passed')
