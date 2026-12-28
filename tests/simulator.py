"""Isolated SBF execution. All keys and protocol accounts are synthetic."""
import hashlib, pathlib, struct, unittest
from solders.account import Account
from solders.instruction import AccountMeta, Instruction
from solders.keypair import Keypair
from solders.litesvm import LiteSVM
from solders.pubkey import Pubkey
from solders.transaction import Transaction
from solders.transaction_metadata import FailedTransactionMetadata

key = Pubkey.from_string
DBC = key("dbcij3LWUppWqq96dh6gJWwBifmcGfLSB5D4DuSMaqN")
TOKEN = key("TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb")
SOL = key("So11111111111111111111111111111111111111112")
PROGRAM = key("FByjKR9Tz82dfdBWVmRv3zm7nJRCYq5eyAJ5mLpSe8By")
binary = pathlib.Path("target/deploy/raywink_registry.so")
def put(buf, pos, value, length=8):
    raw = value.to_bytes(length, "little") if isinstance(value,int) else bytes(value)
    buf[pos:pos+len(raw)] = raw

class Registry(unittest.TestCase):
    def setUp(self):
        self.vm = LiteSVM()
        self.vm.add_program(PROGRAM, binary.read_bytes())
        self.user = Keypair()
        self.creator = self.user.pubkey()
        self.vm.airdrop(self.creator, 2_000_000_000)
        self.mint,self.cfg = Pubkey.new_unique(), Pubkey.new_unique()
        self.pool = Pubkey.find_program_address([b"pool", bytes(self.cfg), *sorted([bytes(self.mint),bytes(SOL)],reverse=True)],DBC)[0]
        self.record,self.bump = Pubkey.find_program_address([b"launch",bytes(self.mint)],PROGRAM)
        m,c,p = bytearray(166),bytearray(1048),bytearray(424)
        put(m,36,10**18);m[44:46]=bytes([9,1]);m[165]=1
        m.extend(struct.pack("<HH",18,64)+bytes(32)+bytes(self.mint))
        m.extend(struct.pack("<HH",19,80)+bytes(32)+bytes(self.mint)+bytes(16))
        put(c,0,bytes([26,108,14,123,116,230,129,43]))
        for offset,value in [(8,SOL),(40,self.creator),(72,self.creator),(104,20000000),(264,201000000000),(344,10**18),(352,10**18)]:
            put(c,offset,value)
        c[232:236]=bytes([0,1,1,9])
        for i,v in [(237,1),(241,100),(244,1),(245,100),(246,1),(365,1)]: c[i]=v
        for j,v in enumerate([5282343616948537,7225546077031099,7922244494054355604900000000000000,18492803431484993,4704093382577716868000000000000000]):put(c,392+j*16,v,16)
        put(p,0,bytes([213,224,5,209,98,69,119,92]))
        for offset,value in [(72,self.cfg),(104,self.creator),(136,self.mint)]:put(p,offset,value)
        p[370]=1
        self.accounts=[(self.mint,m,TOKEN),(self.cfg,c,DBC),(self.pool,p,DBC)]

    def submit(self,amount=100000000,sign=True):
        for addr,data,owner in self.accounts:
            self.vm.set_account(addr,Account(20_000_000,bytes(data),owner))
        args=[AccountMeta(self.creator,sign,True)]
        args.extend(AccountMeta(a,False,False) for a,_,_ in self.accounts)
        args.extend([AccountMeta(self.record,False,True),AccountMeta(Pubkey.default(),False,False)])
        data=hashlib.sha256(b"global:register_launch").digest()[:8]+struct.pack("<Q",amount)
        payer=self.user if sign else Keypair()
        if not sign:self.vm.airdrop(payer.pubkey(),1_000_000_000)
        tx=Transaction.new_signed_with_payer([Instruction(PROGRAM,data,args)],payer.pubkey(),[payer],self.vm.latest_blockhash())
        return self.vm.send_transaction(tx)

    def reject(self,**kwargs):
        result=self.submit(**kwargs)
        self.assertIsInstance(result,FailedTransactionMetadata)
        self.assertTrue(any("Program "+str(PROGRAM)+" invoke" in log for log in result.meta().logs()))
        self.assertIsNone(self.vm.get_account(self.record))

    def test_registration(self):
        before=self.vm.get_balance(self.creator)
        tx=self.submit()
        self.assertNotIsInstance(tx,FailedTransactionMetadata,str(tx))
        record=self.vm.get_account(self.record)
        self.assertEqual(record.owner,PROGRAM)
        self.assertEqual(len(record.data),171)
        self.assertEqual(record.data[:8],hashlib.sha256(b"account:LaunchRecord").digest()[:8])
        self.assertEqual(record.data[8:10],bytes([1,self.bump]))
        self.assertEqual(record.data[10:138],b"".join(map(bytes,[self.creator,self.mint,self.cfg,self.pool])))
        self.assertEqual(struct.unpack_from("<QQ",record.data,138),(10**18,100000000))
        self.assertEqual(before-self.vm.get_balance(self.creator),record.lamports+5000)
        for addr,data,_ in self.accounts:self.assertEqual(self.vm.get_account(addr).data,bytes(data))
        print("simulation CU",tx.compute_units_consumed(),"record lamports",record.lamports)
        self.assertIsInstance(self.submit(200000000),FailedTransactionMetadata)
        self.assertEqual(self.vm.get_account(self.record).data,record.data)

    def test_missing_creator_signature(self):self.reject(sign=False)
    def test_bounds(self):
        for amount in (9999999,10000000001): self.reject(amount=amount)
    def test_minimum(self):self.assertNotIsInstance(self.submit(10000000),FailedTransactionMetadata)
    def test_migration_flag_and_maximum(self):
        self.accounts[2][1][305]=1
        self.assertNotIsInstance(self.submit(10000000000),FailedTransactionMetadata)
        self.assertEqual(self.vm.get_account(self.record).data[-1],1)
    def test_wrong_pda(self):
        self.record=Pubkey.new_unique();self.reject()
    def test_wrong_pool(self):
        _,d,o=self.accounts[2];self.accounts[2]=(Pubkey.new_unique(),d,o);self.reject()
    def test_unsupported_extension(self):
        self.accounts[0][1].extend(struct.pack("<HH",14,64)+bytes(64));self.reject()

def negative(i,offset):
    def case(self):
        if offset=="owner":
            a,d,_=self.accounts[i];self.accounts[i]=(a,d,Pubkey.new_unique())
        elif offset=="short":del self.accounts[i][1][50:]
        else:self.accounts[i][1][offset]^=1
        self.reject()
    return case
for i,offsets in enumerate([[0,36,44,45,46,165,238],[0,8,40,72,104,112,136,184,200,220,232,233,234,235,237,241,243,245,246,247,264,296,344,352,365,368,392,408,424,440,456,488],[0,72,104,136,370]]):
    for pos in offsets+["short","owner"]:setattr(Registry,f"test_reject_{i}_{pos}",negative(i,pos))
if __name__=="__main__":unittest.main()
