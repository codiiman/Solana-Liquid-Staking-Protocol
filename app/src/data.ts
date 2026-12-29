export interface ValidatorRow {
  name: string;
  vote: string;
  score: number;
  mevBoostBps: number;
  commissionBps: number;
  stakeSol: number;
}

export interface ProtocolSnapshot {
  tvlSol: number;
  exchangeRate: number;
  apy: number;
  mevApy: number;
  reserveSol: number;
  hsolSupply: number;
  validators: ValidatorRow[];
}

export const DEMO_SNAPSHOT: ProtocolSnapshot = {
  tvlSol: 1_284_420.55,
  exchangeRate: 1.0734,
  apy: 8.42,
  mevApy: 1.86,
  reserveSol: 96_210.12,
  hsolSupply: 1_196_590.4,
  validators: [
    {
      name: 'Demo Prime',
      vote: 'He1iosVote111111111111111111111111111111111',
      score: 9820,
      mevBoostBps: 1400,
      commissionBps: 500,
      stakeSol: 312_400,
    },
    {
      name: 'Jito-aligned A',
      vote: 'JitoA11111111111111111111111111111111111111',
      score: 9610,
      mevBoostBps: 1800,
      commissionBps: 700,
      stakeSol: 288_110,
    },
    {
      name: 'Marinade-style B',
      vote: 'MariB11111111111111111111111111111111111111',
      score: 9440,
      mevBoostBps: 900,
      commissionBps: 600,
      stakeSol: 241_880,
    },
    {
      name: 'Independent C',
      vote: 'IndeC11111111111111111111111111111111111111',
      score: 9105,
      mevBoostBps: 600,
      commissionBps: 800,
      stakeSol: 198_030,
    },
  ],
};
