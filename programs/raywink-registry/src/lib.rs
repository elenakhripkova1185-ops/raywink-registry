use anchor_lang::prelude::*;

// Local fixture ID. No deployment authority or mainnet deployment is implied.
declare_id!("Gdo2ttV6eZXEPmD6Xwe8yD59eaBariNyfs2BU2QVmbcg");

const DBC: Pubkey = pubkey!("dbcij3LWUppWqq96dh6gJWwBifmcGfLSB5D4DuSMaqN");
const TOKEN: Pubkey = pubkey!("TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb");
const SOL: Pubkey = pubkey!("So11111111111111111111111111111111111111112");
const SUPPLY: u64 = 1_000_000_000_000_000_000;
const CONFIG_TAG: [u8; 8] = [26, 108, 14, 123, 116, 230, 129, 43];
const POOL_TAG: [u8; 8] = [213, 224, 5, 209, 98, 69, 119, 92];

#[program]
pub mod raywink_registry {
    use super::*;

    pub fn register_launch(ctx: Context<RegisterLaunch>, declared_buy: u64) -> Result<()> {
        let a = ctx.accounts;
        require!(
            (10_000_000..=10_000_000_000).contains(&declared_buy),
            Fault::Buy
        );
        let mint = a.mint.key();
        let creator = a.creator.key();
        let config = a.config.key();
        check_mint(&a.mint.try_borrow_data()?, mint)?;
        check_config(&a.config.try_borrow_data()?, creator)?;
        let migrated = check_pool(
            &a.pool.try_borrow_data()?,
            a.pool.key(),
            creator,
            mint,
            config,
        )?;
        let now = Clock::get()?;
        a.record.set_inner(LaunchRecord {
            version: 1,
            bump: ctx.bumps.record,
            creator,
            mint,
            config,
            pool: a.pool.key(),
            observed_supply: SUPPLY,
            creator_declared_buy_lamports: declared_buy,
            registered_slot: now.slot,
            registered_at: now.unix_timestamp,
            migrated_at_registration: migrated,
        });
        Ok(())
    }
}

#[derive(Accounts)]
pub struct RegisterLaunch<'info> {
    #[account(mut)]
    pub creator: Signer<'info>,
    /// CHECK: program ownership, mint header and extensions are checked below.
    #[account(owner = TOKEN)]
    pub mint: UncheckedAccount<'info>,
    /// CHECK: pinned DBC layout and RLS fields checked below.
    #[account(owner = DBC)]
    pub config: UncheckedAccount<'info>,
    /// CHECK: pinned DBC layout, PDA and references checked below.
    #[account(owner = DBC)]
    pub pool: UncheckedAccount<'info>,
    #[account(init, payer = creator, space = 8 + LaunchRecord::INIT_SPACE,
        seeds = [b"launch", mint.key().as_ref()], bump)]
    pub record: Account<'info, LaunchRecord>,
    pub system_program: Program<'info, System>,
}

#[account]
#[derive(InitSpace)]
pub struct LaunchRecord {
    pub version: u8,
    pub bump: u8,
    pub creator: Pubkey,
    pub mint: Pubkey,
    pub config: Pubkey,
    pub pool: Pubkey,
    pub observed_supply: u64,
    pub creator_declared_buy_lamports: u64,
    pub registered_slot: u64,
    pub registered_at: i64,
    pub migrated_at_registration: bool,
}

// Accounts are untrusted bytes. Offsets include the 8-byte Anchor discriminator.
// Layout reference: Meteora DBC SDK 2.0.0 DynamicBondingCurveIdl.
fn check_config(d: &[u8], creator: Pubkey) -> Result<()> {
    require!(d.len() == 1048 && d[..8] == CONFIG_TAG, Fault::Config);
    require!(
        &d[8..40] == SOL.as_ref()
            && &d[40..72] == creator.as_ref()
            && &d[72..104] == creator.as_ref(),
        Fault::Config
    );
    require!(
        d[104..112] == 20_000_000u64.to_le_bytes()
            && zero(&d[112..131])
            && d[136] == 0
            && d[184] == 0
            && d[200] == 0
            && d[220] == 0,
        Fault::Config
    );
    require!(
        d[232..236] == [0, 1, 1, 9]
            && d[237] == 1
            && d[239..244] == [0, 0, 100, 0, 0]
            && d[245..249] == [100, 1, 0, 0]
            && d[365] == 1,
        Fault::Config
    );
    require!(
        d[264..272] == 201_000_000_000u64.to_le_bytes()
            && zero(&d[296..336])
            && d[344..352] == SUPPLY.to_le_bytes()
            && d[352..360] == SUPPLY.to_le_bytes()
            && zero(&d[368..376]),
        Fault::Config
    );
    let values: [u128; 5] = [
        5282343616948537,
        7225546077031099,
        7922244494054355604900000000000000,
        18492803431484993,
        4704093382577716868000000000000000,
    ];
    for (field, expected) in d[392..472].chunks_exact(16).zip(values) {
        require!(field == expected.to_le_bytes(), Fault::Curve);
    }
    require!(
        d[472..].chunks_exact(32).all(|p| zero(&p[16..])),
        Fault::Curve
    );
    Ok(())
}

fn check_pool(
    d: &[u8],
    pool: Pubkey,
    creator: Pubkey,
    mint: Pubkey,
    config: Pubkey,
) -> Result<bool> {
    require!(
        d.len() == 424 && d[..8] == POOL_TAG && mint != SOL,
        Fault::Pool
    );
    let (hi, lo) = if mint > SOL { (mint, SOL) } else { (SOL, mint) };
    let expected =
        Pubkey::find_program_address(&[b"pool", config.as_ref(), hi.as_ref(), lo.as_ref()], &DBC).0;
    require!(
        pool == expected
            && &d[72..104] == config.as_ref()
            && &d[104..136] == creator.as_ref()
            && &d[136..168] == mint.as_ref()
            && d[370] == 1
            && d[305] <= 1,
        Fault::Pool
    );
    Ok(d[305] == 1)
}

fn zero(d: &[u8]) -> bool {
    d.iter().all(|v| *v == 0)
}

fn check_mint(d: &[u8], mint: Pubkey) -> Result<()> {
    require!(
        d.len() >= 82
            && zero(&d[..4])
            && d[36..44] == SUPPLY.to_le_bytes()
            && d[44] == 9
            && d[45] == 1
            && zero(&d[46..50]),
        Fault::Mint
    );
    if d.len() == 82 {
        return Ok(());
    }
    require!(d.len() >= 166 && d[165] == 1, Fault::Mint);
    let mut tail = &d[166..];
    let mut seen = 0u8;
    while !tail.is_empty() {
        if tail[0] == 0 && zero(tail) {
            break;
        }
        require!(tail.len() >= 4, Fault::Extension);
        let kind = u16::from_le_bytes([tail[0], tail[1]]);
        let size = u16::from_le_bytes([tail[2], tail[3]]) as usize;
        require!(size >= 64 && tail.len() >= 4 + size, Fault::Extension);
        let data = &tail[4..4 + size];
        let bit = match kind {
            18 if size == 64 => 1,
            19 if zero(&data[..32]) => 2,
            _ => return err!(Fault::Extension),
        };
        require!(
            seen & bit == 0 && &data[32..64] == mint.as_ref(),
            Fault::Extension
        );
        seen |= bit;
        tail = &tail[4 + size..];
    }
    Ok(())
}

#[error_code]
pub enum Fault {
    #[msg("Declared first buy outside RLS-1 range")]
    Buy,
    #[msg("Mint header does not match RLS-1")]
    Mint,
    #[msg("Unsupported mint extension")]
    Extension,
    #[msg("Unexpected DBC configuration")]
    Config,
    #[msg("Unexpected curve")]
    Curve,
    #[msg("Pool association failed")]
    Pool,
}
