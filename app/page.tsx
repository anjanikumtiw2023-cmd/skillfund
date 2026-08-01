"use client";

import { useState } from "react";

const campaigns = [
  {
    category: "Web development",
    title: "Full-Stack Developer Certification",
    learner: "Aarav Sharma",
    progress: 60,
    milestones: "3 of 5 milestones",
    funded: "1,250 XLM",
    accent: "blue",
  },
  {
    category: "Product design",
    title: "UX Research Bootcamp",
    learner: "Maya Patel",
    progress: 40,
    milestones: "2 of 5 milestones",
    funded: "860 XLM",
    accent: "coral",
  },
  {
    category: "Data science",
    title: "Applied Data Analytics",
    learner: "Kabir Mehta",
    progress: 75,
    milestones: "3 of 4 milestones",
    funded: "1,680 XLM",
    accent: "sage",
  },
];

export default function Home() {
  const [wallet, setWallet] = useState(false);
  const [showCreate, setShowCreate] = useState(false);
  const [notice, setNotice] = useState("");

  function connectWallet() {
    setWallet((connected) => !connected);
    setNotice(wallet ? "Wallet disconnected." : "Demo wallet connected on Stellar Testnet.");
  }

  function submitCampaign(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setShowCreate(false);
    setNotice("Campaign draft created. Contract submission will be enabled after deployment.");
  }

  return (
    <main>
      {notice && (
        <button className="notice" onClick={() => setNotice("")} aria-label="Dismiss message">
          {notice}<span>×</span>
        </button>
      )}

      <header className="site-header">
        <a className="brand" href="#top" aria-label="SkillFund home">
          <span className="brand-mark"><i /><i /><b>✦</b></span>
          <span>SkillFund</span>
        </a>
        <nav aria-label="Primary navigation">
          <a href="#campaigns">Campaigns</a>
          <a href="#how">How it works</a>
          <a href="#dashboard">My dashboard</a>
        </nav>
        <button className={`wallet-button ${wallet ? "connected" : ""}`} onClick={connectWallet}>
          <span>✦</span>{wallet ? "GCKZ…7Q2P" : "Connect wallet"}
        </button>
      </header>

      <section className="hero" id="top">
        <div className="hero-copy">
          <p className="eyebrow">Education grants, powered by Stellar</p>
          <h1>Fund learning.<br />Reward progress<span>.</span></h1>
          <p className="hero-text">Milestone-based education grants on Stellar. Fund a learner, follow their progress, and release support as goals are completed.</p>
          <div className="hero-actions">
            <a className="button primary" href="#campaigns">Explore campaigns</a>
            <button className="button secondary" onClick={() => setShowCreate(true)}>Create a campaign</button>
          </div>
          <div className="trust-row">
            <span><b>24</b> active learners</span>
            <span><b>8,420 XLM</b> transparently funded</span>
            <span><b>100%</b> milestone-controlled</span>
          </div>
        </div>

        <div className="hero-visual" aria-label="Featured SkillFund campaign">
          <div className="shape shape-blue" /><div className="shape shape-gold" /><div className="shape shape-coral" />
          <div className="book-stack"><span>&lt;/&gt;</span></div>
          <article className="featured-card">
            <div className="course-icon">&lt;/&gt;</div>
            <p className="card-kicker">Featured campaign</p>
            <h2>Full-Stack Developer Certification</h2>
            <div className="rule" />
            <div className="milestone-title"><b>3 of 5 milestones</b><span>60%</span></div>
            <div className="steps" aria-label="3 of 5 milestones completed">
              {[1,2,3,4,5].map((step) => <i key={step} className={step <= 3 ? "done" : ""}>{step <= 3 ? "✓" : ""}</i>)}
            </div>
            <div className="funded"><span>◎</span><b>1,250 XLM funded</b></div>
          </article>
        </div>
      </section>

      <section className="section" id="campaigns">
        <div className="section-heading">
          <div><p className="eyebrow">Transparent progress</p><h2>Campaigns worth backing</h2></div>
          <p>Every grant is divided into clear learning milestones. Funds move only when progress is reviewed and approved.</p>
        </div>
        <div className="campaign-grid">
          {campaigns.map((campaign) => (
            <article className={`campaign-card ${campaign.accent}`} key={campaign.title}>
              <span className="category">{campaign.category}</span>
              <h3>{campaign.title}</h3>
              <p>by {campaign.learner}</p>
              <div className="campaign-progress"><i style={{width: `${campaign.progress}%`}} /></div>
              <div className="campaign-meta"><span>{campaign.milestones}</span><b>{campaign.funded}</b></div>
              <button onClick={() => setNotice(`${campaign.title} opened in demo mode.`)}>View campaign <span>→</span></button>
            </article>
          ))}
        </div>
      </section>

      <section className="how-section" id="how">
        <p className="eyebrow">Built for accountability</p>
        <h2>Support that follows progress</h2>
        <div className="how-grid">
          {[
            ["01", "Create a learning plan", "A learner defines a goal, funding request, reviewer, and measurable milestones."],
            ["02", "Fund securely", "A sponsor deposits support into a Soroban contract instead of sending it all at once."],
            ["03", "Verify and release", "Evidence is reviewed and the approved milestone amount is released transparently."],
          ].map(([number,title,copy]) => <article key={number}><span>{number}</span><h3>{title}</h3><p>{copy}</p></article>)}
        </div>
      </section>

      <section className="dashboard-section" id="dashboard">
        <div><p className="eyebrow">One clear workspace</p><h2>Your impact, in one place.</h2><p>Track sponsored learners, pending reviews, released funds, and verifiable Stellar activity without spreadsheets.</p></div>
        <div className="dashboard-card">
          <div><span>Total sponsored</span><b>2,970 XLM</b></div>
          <div><span>Milestones released</span><b>8</b></div>
          <div><span>Awaiting review</span><b>2</b></div>
          <div className="activity"><i>✓</i><span><b>Frontend foundations approved</b><small>350 XLM released · Testnet</small></span></div>
        </div>
      </section>

      <footer><a className="brand" href="#top"><span className="brand-mark small"><i /><i /></span><span>SkillFund</span></a><p>Milestone-based education grants on Stellar.</p><span>Testnet MVP · 2026</span></footer>

      {showCreate && (
        <div className="modal-backdrop" role="presentation" onMouseDown={() => setShowCreate(false)}>
          <div className="modal" role="dialog" aria-modal="true" aria-labelledby="create-title" onMouseDown={(e) => e.stopPropagation()}>
            <button className="close" onClick={() => setShowCreate(false)} aria-label="Close">×</button>
            <p className="eyebrow">New learning grant</p><h2 id="create-title">Create a campaign</h2>
            <form onSubmit={submitCampaign}>
              <label>Campaign title<input required placeholder="e.g. Frontend Developer Certification" /></label>
              <label>Learning goal<textarea required placeholder="What will you learn and build?" /></label>
              <div className="form-row"><label>Requested amount<input required type="number" min="1" placeholder="1250" /></label><label>Milestones<select defaultValue="5"><option>3</option><option>4</option><option>5</option><option>6</option></select></label></div>
              <button className="button primary" type="submit">Save campaign draft</button>
              <small>This prototype saves a draft only. No blockchain transaction is submitted.</small>
            </form>
          </div>
        </div>
      )}
    </main>
  );
}
