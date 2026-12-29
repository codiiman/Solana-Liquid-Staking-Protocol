import { useMemo, useState } from 'react';
import { WalletMultiButton } from '@solana/wallet-adapter-react-ui';
import { useWallet } from '@solana/wallet-adapter-react';
import { DEMO_SNAPSHOT } from './data';

type Tab = 'stake' | 'unstake' | 'delayed';

export function App() {
  const { connected, publicKey } = useWallet();
  const snap = DEMO_SNAPSHOT;
  const [tab, setTab] = useState<Tab>('stake');
  const [amount, setAmount] = useState('1.0');
  const [status, setStatus] = useState<string | null>(null);

  const parsed = Number(amount) || 0;
  const preview = useMemo(() => {
    if (tab === 'stake') {
      return {
        label: 'You receive',
        value: `${(parsed / snap.exchangeRate).toFixed(4)} hSOL`,
      };
    }
    const feeBps = tab === 'unstake' ? 30 : 10;
    const gross = parsed * snap.exchangeRate;
    const net = gross * (1 - feeBps / 10_000);
    return {
      label: tab === 'unstake' ? 'Instant SOL out' : 'SOL claimable after cooldown',
      value: `${net.toFixed(4)} SOL`,
    };
  }, [parsed, snap.exchangeRate, tab]);

  function submit() {
    if (!connected) {
      setStatus('Connect a wallet to submit a transaction.');
      return;
    }
    setStatus(
      `Prepared ${tab} for ${parsed} ${tab === 'stake' ? 'SOL' : 'hSOL'}. Wire this action to @demo/sdk after the program is deployed.`,
    );
  }

  return (
    <div className="page">
      <header className="topbar">
        <div className="brand">
          <span className="mark">H</span>
          <div>
            <strong>Liquid Staking</strong>
            <small>MEV liquid staking</small>
          </div>
        </div>
        <nav>
          <a href="#stake">Stake</a>
          <a href="#validators">Validators</a>
          <a href="#mev">MEV</a>
        </nav>
        <WalletMultiButton />
      </header>

      <section className="hero">
        <p className="eyebrow">Marinade-style pool · Jito-style MEV</p>
        <h1>Stake SOL. Hold hSOL. Earn inflation and MEV.</h1>
        <p className="lede">
          The protocol issues a liquid staking derivative whose exchange rate rises as validator
          rewards and harvested MEV tips accrue to the pool. Instant unstake draws from the
          reserve; delayed unstake uses epoch tickets.
        </p>
        <div className="stats">
          <Stat label="TVL" value={`${snap.tvlSol.toLocaleString()} SOL`} />
          <Stat label="hSOL / SOL" value={snap.exchangeRate.toFixed(4)} />
          <Stat label="Estimated APY" value={`${snap.apy.toFixed(2)}%`} />
          <Stat label="MEV APY" value={`${snap.mevApy.toFixed(2)}%`} />
        </div>
      </section>

      <main className="grid" id="stake">
        <section className="card ticket">
          <div className="tabs">
            <button className={tab === 'stake' ? 'active' : ''} onClick={() => setTab('stake')}>
              Stake
            </button>
            <button className={tab === 'unstake' ? 'active' : ''} onClick={() => setTab('unstake')}>
              Instant unstake
            </button>
            <button className={tab === 'delayed' ? 'active' : ''} onClick={() => setTab('delayed')}>
              Delayed unstake
            </button>
          </div>

          <label>
            Amount
            <div className="amount">
              <input value={amount} onChange={(e) => setAmount(e.target.value)} />
              <span>{tab === 'stake' ? 'SOL' : 'hSOL'}</span>
            </div>
          </label>

          <div className="preview">
            <span>{preview.label}</span>
            <strong>{preview.value}</strong>
          </div>

          <ul className="meta">
            <li>
              Reserve liquidity <b>{snap.reserveSol.toLocaleString()} SOL</b>
            </li>
            <li>
              Instant unstake fee <b>0.30%</b>
            </li>
            <li>
              Delayed unstake fee <b>0.10%</b>
            </li>
          </ul>

          <button className="primary" onClick={submit}>
            {connected ? 'Submit' : 'Connect wallet to continue'}
          </button>
          {status && <p className="status">{status}</p>}
          {publicKey && <p className="wallet">Connected {publicKey.toBase58()}</p>}
        </section>

        <section className="card" id="mev">
          <h2>How yield is produced</h2>
          <ol className="flow">
            <li>SOL deposits mint hSOL at the current pool exchange rate.</li>
            <li>The keeper delegates reserve SOL across scored validators.</li>
            <li>Inflation rewards increase stake vault balances and pool TVL.</li>
            <li>Searchers / tip routers deposit MEV into the pool vault.</li>
            <li>Harvest folds net MEV into the reserve, lifting hSOL redemption value.</li>
          </ol>
          <p className="note">
            Demo figures are shown until the app is pointed at a live pool via `VITE_RPC_URL`
            and `VITE_PROGRAM_ID`.
          </p>
        </section>
      </main>

      <section className="card validators" id="validators">
        <h2>Validator set</h2>
        <table>
          <thead>
            <tr>
              <th>Validator</th>
              <th>Score</th>
              <th>MEV boost</th>
              <th>Commission</th>
              <th>Stake</th>
            </tr>
          </thead>
          <tbody>
            {snap.validators.map((v) => (
              <tr key={v.vote}>
                <td>
                  <b>{v.name}</b>
                  <small>{v.vote}</small>
                </td>
                <td>{v.score}</td>
                <td>{(v.mevBoostBps / 100).toFixed(1)}%</td>
                <td>{(v.commissionBps / 100).toFixed(1)}%</td>
                <td>{v.stakeSol.toLocaleString()} SOL</td>
              </tr>
            ))}
          </tbody>
        </table>
      </section>

      <footer>
        Liquid Staking Protocol · hSOL liquid staking derivative · Not affiliated with Marinade or Jito
      </footer>
    </div>
  );
}

function Stat({ label, value }: { label: string; value: string }) {
  return (
    <div className="stat">
      <span>{label}</span>
      <strong>{value}</strong>
    </div>
  );
}
