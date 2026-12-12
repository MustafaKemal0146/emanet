// Copyright © 2026 Mustafa Kemal Çıngıl
// SPDX-License-Identifier: AGPL-3.0-only
// Bu dosya arac/maket_donustur.py ile maket/sablon.html'den üretilir; elle düzenleme.
/* eslint-disable */
import { Fragment } from 'react';

export function Gorunum({ v }: { v: any }) {
  return (
    <div ref={v.winRef} onClick={v.winClick} style={{position: "relative", height: "100vh", background: "#F3F7FD", overflow: "hidden", display: "flex", flexDirection: "column"}}>
      {" "}
      <div onMouseDown={v.winDrag} onDoubleClick={v.winMax} style={{height: "40px", flex: "none", display: "flex", alignItems: "center", gap: "12px", padding: "0 8px 0 14px", background: "#071733", userSelect: "none", color: "#CFDCF2", fontSize: "13px"}}>
        {" "}
        <svg width="20" height="20" viewBox="0 0 28 28" aria-hidden="true">
          <rect width="28" height="28" rx="7" fill="#1D5BD8" />
          <circle cx="14" cy="12" r="3.6" fill="#fff" />
          <path d="M12.4 14.5h3.2l1 6h-5.2z" fill="#fff" />
        </svg>
        {" "}
        <span style={{color: "#fff", fontWeight: "600"}}>
          {"Emanet"}
        </span>
        {" "}
        <span style={{color: "#4C6FA8"}}>
          {"/"}
        </span>
        {" "}
        <span style={{display: "inline-flex", alignItems: "center", gap: "6px"}}>
          <svg className="ic ic16" viewBox="0 0 24 24" aria-hidden="true">
            <path d={v.ic.usb} />
          </svg>
          {v.usbName}
        </span>
        {" "}
        {v.appMode ? (
          <>
          {" "}
          <span style={{margin: "0 auto", display: "inline-flex", alignItems: "center", gap: "8px", height: "26px", padding: "0 12px", borderRadius: "13px", background: "#102B57", color: "#E3EDFF", fontSize: "12px"}}>
            {" "}
            <span style={{position: "relative", width: "8px", height: "8px"}}>
              <span style={{position: "absolute", inset: "0", borderRadius: "50%", background: "#7FA8F5", animation: "pulse 1.8s ease-out infinite"}} />
              <span style={{position: "absolute", inset: "0", borderRadius: "50%", background: "#7FA8F5"}} />
            </span>
            {" Kasa açık · "}
            <span className="mono">
              {v.idleText}
            </span>
            {" sonra kilitlenir"}
          </span>
          {" "}
          </>
        ) : null}
        {" "}
        {v.centerMode ? (
          <>
          {" "}
          <span style={{margin: "0 auto", display: "inline-flex", alignItems: "center", gap: "8px", height: "26px", padding: "0 12px", borderRadius: "13px", background: "#102B57", color: "#CFDCF2", fontSize: "12px"}}>
            <svg className="ic ic16" viewBox="0 0 24 24" aria-hidden="true">
              <path d={v.ic.lock} />
            </svg>
            {v.topState}
          </span>
          {" "}
          </>
        ) : null}
        {" "}
        <span style={{display: "flex", gap: "2px", color: "#8FA6CC"}}>
          {" "}
          <button className="wb" onClick={v.winMin} aria-label="Simge durumuna küçült">
            <svg className="ic ic16" viewBox="0 0 24 24">
              <path d="M6 12h12" />
            </svg>
          </button>
          {" "}
          <button className="wb" onClick={v.winMax} aria-label="Ekranı kapla">
            <svg className="ic ic16" viewBox="0 0 24 24">
              <path d="M6 6h12v12H6z" />
            </svg>
          </button>
          {" "}
          <button className="wb wbx" onClick={v.winClose} aria-label="Kilitle ve kapat">
            <svg className="ic ic16" viewBox="0 0 24 24">
              <path d="M6 6l12 12M18 6L6 18" />
            </svg>
          </button>
          {" "}
        </span>
        {" "}
      </div>
      {" "}
      <div style={{flex: "1 1 0", minHeight: "0", display: "flex", position: "relative"}}>
        {" "}
        {v.centerMode ? (
          <>
          {" "}
          <div style={{width: "400px", flex: "none", position: "relative", overflow: "hidden", background: "#0A1F44", color: "#fff", padding: "40px", boxSizing: "border-box", display: "flex", flexDirection: "column", justifyContent: "space-between"}}>
            {" "}
            <svg width="400" height="440" viewBox="0 0 400 440" fill="none" aria-hidden="true" style={{position: "absolute", left: "-20px", top: "96px"}}>
              <defs>
                <linearGradient id="izgaraSol" x1="0" y1="0" x2="0" y2="1">
                  <stop offset="0" stopColor="#0A1F44" stopOpacity=".95" />
                  <stop offset=".35" stopColor="#0A1F44" stopOpacity="0" />
                  <stop offset=".6" stopColor="#0A1F44" stopOpacity="0" />
                  <stop offset="1" stopColor="#0A1F44" stopOpacity="1" />
                </linearGradient>
                <radialGradient id="izgaraIsik" cx=".55" cy=".52" r=".5">
                  <stop offset="0" stopColor="#1D5BD8" stopOpacity=".35" />
                  <stop offset="1" stopColor="#1D5BD8" stopOpacity="0" />
                </radialGradient>
              </defs>
              <rect className="hucre" x="0" y="0" width="30" height="30" rx="7" fill="#3B7BF0" fillOpacity=".75" style={{animationDelay: "5.6s"}} />
              <rect x="40" y="0" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect className="hucre" x="80" y="0" width="30" height="30" rx="7" fill="#3B7BF0" fillOpacity=".75" style={{animationDelay: "5.1s"}} />
              <rect x="120" y="0" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect className="hucre" x="160" y="0" width="30" height="30" rx="7" fill="#3B7BF0" fillOpacity=".75" style={{animationDelay: "0.4s"}} />
              <rect x="200" y="0" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect x="240" y="0" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect x="280" y="0" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect x="320" y="0" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect x="360" y="0" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect x="0" y="40" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect x="40" y="40" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect className="hucre" x="80" y="40" width="30" height="30" rx="7" fill="#3B7BF0" fillOpacity=".75" style={{animationDelay: "0.3s"}} />
              <rect x="120" y="40" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect x="160" y="40" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect className="hucre" x="200" y="40" width="30" height="30" rx="7" fill="#3B7BF0" fillOpacity=".75" style={{animationDelay: "8.6s"}} />
              <rect x="240" y="40" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect x="280" y="40" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect className="hucre" x="320" y="40" width="30" height="30" rx="7" fill="#3B7BF0" fillOpacity=".75" style={{animationDelay: "5.2s"}} />
              <rect className="hucre" x="360" y="40" width="30" height="30" rx="7" fill="#3B7BF0" fillOpacity=".75" style={{animationDelay: "7.9s"}} />
              <rect x="0" y="80" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect x="40" y="80" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect x="80" y="80" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect x="120" y="80" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect x="160" y="80" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect x="200" y="80" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect x="240" y="80" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect className="hucre" x="280" y="80" width="30" height="30" rx="7" fill="#3B7BF0" fillOpacity=".75" style={{animationDelay: "5.9s"}} />
              <rect className="hucre" x="320" y="80" width="30" height="30" rx="7" fill="#3B7BF0" fillOpacity=".75" style={{animationDelay: "1.5s"}} />
              <rect className="hucre" x="360" y="80" width="30" height="30" rx="7" fill="#3B7BF0" fillOpacity=".75" style={{animationDelay: "4.0s"}} />
              <rect className="hucre" x="0" y="120" width="30" height="30" rx="7" fill="#3B7BF0" fillOpacity=".75" style={{animationDelay: "1.2s"}} />
              <rect x="40" y="120" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect x="80" y="120" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect className="hucre" x="120" y="120" width="30" height="30" rx="7" fill="#3B7BF0" fillOpacity=".75" style={{animationDelay: "7.0s"}} />
              <rect x="160" y="120" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect className="hucre" x="200" y="120" width="30" height="30" rx="7" fill="#3B7BF0" fillOpacity=".75" style={{animationDelay: "1.2s"}} />
              <rect x="240" y="120" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect x="280" y="120" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect x="320" y="120" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect x="360" y="120" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect x="0" y="160" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect x="40" y="160" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect className="hucre" x="80" y="160" width="30" height="30" rx="7" fill="#3B7BF0" fillOpacity=".75" style={{animationDelay: "4.8s"}} />
              <rect className="hucre" x="120" y="160" width="30" height="30" rx="7" fill="#3B7BF0" fillOpacity=".75" style={{animationDelay: "2.8s"}} />
              <rect className="hucre" x="160" y="160" width="30" height="30" rx="7" fill="#3B7BF0" fillOpacity=".75" style={{animationDelay: "6.9s"}} />
              <rect x="200" y="160" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect x="240" y="160" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect x="280" y="160" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect x="320" y="160" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect x="360" y="160" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect x="0" y="200" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect x="40" y="200" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect x="80" y="200" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect className="hucre" x="120" y="200" width="30" height="30" rx="7" fill="#3B7BF0" fillOpacity=".75" style={{animationDelay: "1.2s"}} />
              <rect x="160" y="200" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect className="hucre" x="200" y="200" width="30" height="30" rx="7" fill="#3B7BF0" fillOpacity=".75" style={{animationDelay: "5.4s"}} />
              <rect x="240" y="200" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect x="280" y="200" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect className="hucre" x="320" y="200" width="30" height="30" rx="7" fill="#3B7BF0" fillOpacity=".75" style={{animationDelay: "1.9s"}} />
              <rect x="360" y="200" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect x="0" y="240" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect x="40" y="240" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect x="80" y="240" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect x="120" y="240" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect x="160" y="240" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect className="hucre" x="200" y="240" width="30" height="30" rx="7" fill="#3B7BF0" fillOpacity=".75" style={{animationDelay: "1.8s"}} />
              <rect x="240" y="240" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect className="hucre" x="280" y="240" width="30" height="30" rx="7" fill="#3B7BF0" fillOpacity=".75" style={{animationDelay: "1.4s"}} />
              <rect className="hucre" x="320" y="240" width="30" height="30" rx="7" fill="#3B7BF0" fillOpacity=".75" style={{animationDelay: "7.6s"}} />
              <rect x="360" y="240" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect x="0" y="280" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect className="hucre" x="40" y="280" width="30" height="30" rx="7" fill="#3B7BF0" fillOpacity=".75" style={{animationDelay: "8.8s"}} />
              <rect x="80" y="280" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect x="120" y="280" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect x="160" y="280" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect x="200" y="280" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect x="240" y="280" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect x="280" y="280" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect x="320" y="280" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect className="hucre" x="360" y="280" width="30" height="30" rx="7" fill="#3B7BF0" fillOpacity=".75" style={{animationDelay: "1.5s"}} />
              <rect x="0" y="320" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect className="hucre" x="40" y="320" width="30" height="30" rx="7" fill="#3B7BF0" fillOpacity=".75" style={{animationDelay: "1.4s"}} />
              <rect className="hucre" x="80" y="320" width="30" height="30" rx="7" fill="#3B7BF0" fillOpacity=".75" style={{animationDelay: "0.5s"}} />
              <rect x="120" y="320" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect x="160" y="320" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect className="hucre" x="200" y="320" width="30" height="30" rx="7" fill="#3B7BF0" fillOpacity=".75" style={{animationDelay: "3.7s"}} />
              <rect x="240" y="320" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect className="hucre" x="280" y="320" width="30" height="30" rx="7" fill="#3B7BF0" fillOpacity=".75" style={{animationDelay: "7.5s"}} />
              <rect x="320" y="320" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect x="360" y="320" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect x="0" y="360" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect x="40" y="360" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect x="80" y="360" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect x="120" y="360" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect x="160" y="360" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect className="hucre" x="200" y="360" width="30" height="30" rx="7" fill="#3B7BF0" fillOpacity=".75" style={{animationDelay: "4.8s"}} />
              <rect className="hucre" x="240" y="360" width="30" height="30" rx="7" fill="#3B7BF0" fillOpacity=".75" style={{animationDelay: "5.3s"}} />
              <rect x="280" y="360" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect x="320" y="360" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect x="360" y="360" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect x="0" y="400" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect x="40" y="400" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect x="80" y="400" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect x="120" y="400" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect x="160" y="400" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect x="200" y="400" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect className="hucre" x="240" y="400" width="30" height="30" rx="7" fill="#3B7BF0" fillOpacity=".75" style={{animationDelay: "1.3s"}} />
              <rect x="280" y="400" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect className="hucre" x="320" y="400" width="30" height="30" rx="7" fill="#3B7BF0" fillOpacity=".75" style={{animationDelay: "0.5s"}} />
              <rect x="360" y="400" width="30" height="30" rx="7" fill="#ffffff" fillOpacity=".04" stroke="#ffffff" strokeOpacity=".06" />
              <rect width="400" height="440" fill="url(#izgaraIsik)" />
              <rect width="400" height="440" fill="url(#izgaraSol)" />
            </svg>
            {" "}
            <div style={{position: "absolute", left: "160px", top: "420px", width: "80px", height: "80px"}} aria-hidden="true">
              {" "}
              <span style={{position: "absolute", inset: "0", borderRadius: "22px", border: "2px solid #7FA8F5", animation: "pulse 2.4s ease-out infinite"}} />
              {" "}
              <span style={{position: "absolute", inset: "0", borderRadius: "22px", border: "2px solid #7FA8F5", animation: "pulse 2.4s ease-out 1.2s infinite"}} />
              {" "}
              <span style={{position: "absolute", inset: "0", borderRadius: "22px", background: "#1D5BD8", display: "flex", alignItems: "center", justifyContent: "center", boxShadow: "0 0 0 8px #12305F, 0 18px 40px rgba(29,91,216,.45)"}}>
                <svg className="ic ic28" viewBox="0 0 24 24" style={{color: "#fff"}}>
                  <path d={v.heroIcon} />
                </svg>
              </span>
              {" "}
            </div>
            {" "}
            <div style={{position: "relative", display: "flex", alignItems: "center", gap: "12px"}}>
              {" "}
              <svg width="36" height="36" viewBox="0 0 28 28" aria-hidden="true">
                <rect width="28" height="28" rx="7" fill="#1D5BD8" />
                <circle cx="14" cy="12" r="3.6" fill="#fff" />
                <path d="M12.4 14.5h3.2l1 6h-5.2z" fill="#fff" />
              </svg>
              {" "}
              <div>
                <div style={{fontSize: "20px", fontWeight: "600", letterSpacing: "-0.01em"}}>
                  {"Emanet"}
                </div>
                <div style={{fontSize: "12px", color: "#9FB6DD"}}>
                  {"Taşınabilir şifreli kasa · 1.0"}
                </div>
              </div>
              {" "}
            </div>
            {" "}
            {v.isSetup ? (
              <>
              {" "}
              <div style={{position: "relative", display: "flex", flexDirection: "column", gap: "14px", marginTop: "auto"}}>
                {" "}
                <div style={{fontSize: "30px", lineHeight: "1.15", fontWeight: "600", letterSpacing: "-0.02em"}}>
                  {"Yeni kasa kur"}
                </div>
                {" "}
                <div style={{fontSize: "14px", lineHeight: "1.6", color: "#CFDCF2"}}>
                  {"Beş adımda USB belleğini şifreli bir kasaya çevir. Hiçbir şey bilgisayara kurulmaz, internet gerekmez."}
                </div>
                {" "}
              </div>
              {" "}
              </>
            ) : null}
            {" "}
            {v.isLockish ? (
              <>
              {" "}
              <div style={{position: "relative", display: "flex", flexDirection: "column", gap: "14px", marginTop: "auto"}}>
                {" "}
                <div style={{fontSize: "30px", lineHeight: "1.15", fontWeight: "600", letterSpacing: "-0.02em"}}>
                  {"Dosyaların USB'de. Anahtarı yalnızca sende."}
                </div>
                {" "}
                <div style={{fontSize: "14px", lineHeight: "1.6", color: "#CFDCF2"}}>
                  {"Her dosya ayrı ayrı şifrelenir. Şifren hiçbir yere gönderilmez, kasa çevrimdışı açılır."}
                </div>
                {" "}
              </div>
              {" "}
              </>
            ) : null}
            {" "}
            <ul style={{position: "relative", listStyle: "none", margin: "28px 0 0", padding: "0", display: "grid", gridTemplateColumns: "repeat(2, minmax(0, 1fr))", gap: "12px", fontSize: "12px", color: "#CFDCF2"}}>
              <li style={{display: "flex", gap: "8px", alignItems: "center"}}>
                <svg className="ic ic16" viewBox="0 0 24 24" style={{color: "#7FA8F5"}} aria-hidden="true">
                  <path d={v.ic.shield} />
                </svg>
                {"XChaCha20-Poly1305"}
              </li>
              <li style={{display: "flex", gap: "8px", alignItems: "center"}}>
                <svg className="ic ic16" viewBox="0 0 24 24" style={{color: "#7FA8F5"}} aria-hidden="true">
                  <path d={v.ic.key} />
                </svg>
                {"Argon2id anahtar türetme"}
              </li>
              <li style={{display: "flex", gap: "8px", alignItems: "center"}}>
                <svg className="ic ic16" viewBox="0 0 24 24" style={{color: "#7FA8F5"}} aria-hidden="true">
                  <path d={v.ic.cpu} />
                </svg>
                {"Windows ve Linux"}
              </li>
              <li style={{display: "flex", gap: "8px", alignItems: "center"}}>
                <svg className="ic ic16" viewBox="0 0 24 24" style={{color: "#7FA8F5"}} aria-hidden="true">
                  <path d={v.ic.wifiOff} />
                </svg>
                {"İnternetsiz çalışır"}
              </li>
            </ul>
            {" "}
          </div>
          {" "}
          <div style={{flex: "1 1 0", minWidth: "0", overflow: "auto", display: "flex", flexDirection: "column"}}>
            {" "}
            {v.isSetup ? (
              <>
              {" "}
              <div style={{flex: "1", boxSizing: "border-box", padding: "32px 56px 28px", display: "flex", flexDirection: "column", gap: "24px", maxWidth: "860px", width: "100%"}}>
                {" "}
                <ol aria-label="Kurulum adımları" style={{listStyle: "none", margin: "0", padding: "0", display: "flex", gap: "10px"}}>
                  {(v.steps || []).map((s: any, i0: number) => (
                    <Fragment key={i0}>
                      <li style={{flex: "1", display: "flex", flexDirection: "column", gap: "10px"}} aria-current={s.cur}>
                        <span style={{height: "4px", borderRadius: "2px", background: "#D8E3F3", overflow: "hidden", display: "block"}}>
                          <span className="grow" style={{display: "block", height: "100%", width: s.w, background: "#1D5BD8"}} />
                        </span>
                        <span style={{display: "flex", alignItems: "center", gap: "8px", fontSize: "12px", color: s.c, fontWeight: s.fw}}>
                          <span style={{width: "22px", height: "22px", flex: "none", borderRadius: "50%", display: "inline-flex", alignItems: "center", justifyContent: "center", background: s.dotBg, color: s.dotC, fontSize: "11px", fontWeight: "600"}}>
                            {s.done ? (
                              <>
                              <svg className="ic ic16" viewBox="0 0 24 24" aria-hidden="true" style={{width: "13px", height: "13px", strokeWidth: "2.6"}}>
                                <path d={v.ic.check} />
                              </svg>
                              </>
                            ) : null}
                            {s.notDone ? (
                              <>
                              {s.no}
                              </>
                            ) : null}
                          </span>
                          {s.l}
                        </span>
                      </li>
                    </Fragment>
                  ))}
                </ol>
                {" "}
                {v.isKur1 ? (
                  <>
                  {" "}
                  <div className="anr" style={{display: "flex", flexDirection: "column", gap: "18px"}}>
                    {" "}
                    <div>
                      <h1 style={{margin: "0", fontSize: "24px", fontWeight: "600", letterSpacing: "-0.01em"}}>
                        {"Kasa hangi USB belleğe kurulsun?"}
                      </h1>
                      <p style={{margin: "6px 0 0", fontSize: "14px", color: "#44546B"}}>
                        {"Var olan dosyalarına dokunulmaz. Emanet, belleğin kökünde kendi klasörünü açar."}
                      </p>
                    </div>
                    {" "}
                    <div role="radiogroup" aria-label="USB bellek" style={{display: "flex", flexDirection: "column", gap: "10px"}}>
                      {" "}
                      {(v.drives || []).map((dr: any, i0: number) => (
                        <Fragment key={i0}>
                          {" "}
                          <label style={{display: "flex", alignItems: "center", gap: "16px", padding: "16px 18px", borderRadius: "12px", border: `1.5px solid ${dr.bd}`, background: dr.bg, cursor: "pointer", transition: "border-color .15s, background-color .15s"}}>
                            {" "}
                            <input type="radio" name="usb" checked={dr.on} onChange={dr.pick} style={{accentColor: "#1D5BD8", width: "18px", height: "18px", margin: "0"}} />
                            {" "}
                            <span style={{width: "44px", height: "44px", flex: "none", borderRadius: "10px", background: "#E3EDFF", color: "#1D5BD8", display: "flex", alignItems: "center", justifyContent: "center"}}>
                              <svg className="ic ic22" viewBox="0 0 24 24" aria-hidden="true">
                                <path d={v.ic.usb} />
                              </svg>
                            </span>
                            {" "}
                            <span style={{flex: "1", minWidth: "0", display: "flex", flexDirection: "column", gap: "6px"}}>
                              {" "}
                              <span style={{display: "flex", alignItems: "center", gap: "10px"}}>
                                <span style={{fontSize: "15px", fontWeight: "600"}}>
                                  {dr.n}
                                </span>
                                <span style={{fontSize: "12px", fontWeight: "600", color: dr.tc, background: dr.tbg, padding: "2px 8px", borderRadius: "10px"}}>
                                  {dr.tag}
                                </span>
                              </span>
                              {" "}
                              <span style={{fontSize: "13px", color: "#44546B"}}>
                                {dr.d}
                              </span>
                              {" "}
                              <span className="bar" style={{height: "6px", maxWidth: "360px"}}>
                                <span className="grow" style={{width: dr.used, background: "#7FA8F5"}} />
                              </span>
                              {" "}
                            </span>
                            {" "}
                          </label>
                          {" "}
                        </Fragment>
                      ))}
                      {" "}
                    </div>
                    {" "}
                    {v.noDrives ? (
                      <>
                      <div className="pop card" style={{display: "flex", gap: "12px", alignItems: "center", padding: "16px 18px", fontSize: "14px", color: "#26364D"}}>
                        <svg className="ic ic22" viewBox="0 0 24 24" style={{color: "#5A6A80"}} aria-hidden="true">
                          <path d={v.ic.usb} />
                        </svg>
                        <span>
                          {"Takılı bir USB bellek bulunamadı. Belleği tak, sonra listeyi yenile."}
                        </span>
                      </div>
                      </>
                    ) : null}
                    {" "}
                    {v.fatWarn ? (
                      <>
                      {" "}
                      <div className="pop" style={{display: "flex", gap: "12px", padding: "14px 16px", borderRadius: "10px", background: "#FDF3E3", border: "1px solid #F2D8AE", color: "#6B3A06", fontSize: "13px", lineHeight: "1.5"}}>
                        <svg className="ic" viewBox="0 0 24 24" aria-hidden="true">
                          <path d={v.ic.alert} />
                        </svg>
                        <span>
                          <b>
                            {"FAT32 4 GB'tan büyük dosyaları tutamaz."}
                          </b>
                          {" Kasa yine kurulur, ama büyük videolar eklenemez. Belleği exFAT olarak biçimlendirirsen bu sınır kalkar (bellekteki her şey silinir)."}
                        </span>
                      </div>
                      {" "}
                      </>
                    ) : null}
                    {" "}
                    <div style={{display: "flex", alignItems: "center", gap: "8px", fontSize: "13px", color: "#5A6A80"}}>
                      <svg className="ic ic16" viewBox="0 0 24 24" aria-hidden="true">
                        <path d={v.ic.info} />
                      </svg>
                      {"Belleğin görünmüyor mu? Taktıktan sonra "}
                      <button className="lnk" onClick={v.refreshDrives}>
                        {"listeyi yenile"}
                      </button>
                      {"."}
                    </div>
                    {" "}
                  </div>
                  {" "}
                  </>
                ) : null}
                {" "}
                {v.isKur2 ? (
                  <>
                  {" "}
                  <div className="anr" style={{display: "flex", flexDirection: "column", gap: "18px"}}>
                    {" "}
                    <div>
                      <h1 style={{margin: "0", fontSize: "24px", fontWeight: "600", letterSpacing: "-0.01em"}}>
                        {"Kasa hangi sistemlerde açılsın?"}
                      </h1>
                      <p style={{margin: "6px 0 0", fontSize: "14px", color: "#44546B"}}>
                        {v.sysIntro}
                      </p>
                    </div>
                    {" "}
                    <div style={{display: "grid", gridTemplateColumns: "repeat(2, minmax(0, 1fr))", gap: "12px"}}>
                      {" "}
                      <label aria-disabled={v.winDis ? "true" : "false"} title={v.winDis ? v.winNote : undefined} style={{display: "flex", gap: "14px", padding: "18px", borderRadius: "12px", border: `1.5px ${v.winDis ? "dashed" : "solid"} ${v.winBd}`, background: v.winBg, cursor: v.winDis ? "not-allowed" : "pointer"}}>
                        {" "}
                        <input type="checkbox" checked={v.win} disabled={v.winDis} onChange={v.togWin} style={{accentColor: "#1D5BD8", width: "18px", height: "18px", margin: "2px 0 0"}} />
                        {" "}
                        <span style={{display: "flex", flexDirection: "column", gap: "4px", opacity: v.winDis ? 0.62 : 1}}>
                          <span style={{fontSize: "15px", fontWeight: "600"}}>
                            {"Windows"}
                          </span>
                          <span style={{fontSize: "13px", color: "#44546B"}}>
                            {"Windows 10 ve 11 · EmanetKasa.exe"}
                          </span>
                          <span style={{fontSize: "12px", color: v.winNoteC}}>
                            {v.winNote}
                          </span>
                        </span>
                        {" "}
                      </label>
                      {" "}
                      <label aria-disabled={v.linDis ? "true" : "false"} title={v.linDis ? v.linNote : undefined} style={{display: "flex", gap: "14px", padding: "18px", borderRadius: "12px", border: `1.5px ${v.linDis ? "dashed" : "solid"} ${v.linBd}`, background: v.linBg, cursor: v.linDis ? "not-allowed" : "pointer"}}>
                        {" "}
                        <input type="checkbox" checked={v.lin} disabled={v.linDis} onChange={v.togLin} style={{accentColor: "#1D5BD8", width: "18px", height: "18px", margin: "2px 0 0"}} />
                        {" "}
                        <span style={{display: "flex", flexDirection: "column", gap: "4px", opacity: v.linDis ? 0.62 : 1}}>
                          <span style={{fontSize: "15px", fontWeight: "600"}}>
                            {"Linux"}
                          </span>
                          <span style={{fontSize: "13px", color: "#44546B"}}>
                            {"x86_64 · EmanetKasa.AppImage"}
                          </span>
                          <span style={{fontSize: "12px", color: v.linNoteC}}>
                            {v.linNote}
                          </span>
                        </span>
                        {" "}
                      </label>
                      {" "}
                    </div>
                    {" "}
                    <div className="card" style={{padding: "16px 18px"}}>
                      {" "}
                      <div style={{fontSize: "12px", fontWeight: "600", color: "#5A6A80", textTransform: "uppercase", letterSpacing: "0.06em", marginBottom: "10px"}}>
                        {"USB'de oluşacak yapı"}
                      </div>
                      {" "}
                      <div className="mono" style={{fontSize: "13px", lineHeight: "1.8", color: "#0B1B33"}}>
                        {" "}
                        <div>
                          {v.usbRoot}
                        </div>
                        {" "}
                        <div>
                          {"└─ Emanet\\"}
                        </div>
                        {" "}
                        {v.win ? (
                          <>
                          <div>
                            {"   ├─ windows\\ "}
                            <span style={{color: "#5A6A80"}}>
                              {"EmanetKasa.exe, emanet.exe, webview2\\"}
                            </span>
                          </div>
                          </>
                        ) : null}
                        {" "}
                        {v.lin ? (
                          <>
                          <div>
                            {"   ├─ linux\\ "}
                            <span style={{color: "#5A6A80"}}>
                              {"EmanetKasa.AppImage, emanet"}
                            </span>
                          </div>
                          </>
                        ) : null}
                        {" "}
                        <div>
                          {"   ├─ kasa\\ "}
                          <span style={{color: "#5A6A80"}}>
                            {"şifreli .mkc dosyaları"}
                          </span>
                        </div>
                        {" "}
                        <div>
                          {"   └─ BENİOKU.txt"}
                        </div>
                        {" "}
                      </div>
                      {" "}
                    </div>
                    {" "}
                    {v.noProg ? (
                      <>
                      <span style={{fontSize: "13px", color: "#A61B1B"}}>
                        {"En az bir sistem seç."}
                      </span>
                      </>
                    ) : null}
                    {" "}
                  </div>
                  {" "}
                  </>
                ) : null}
                {" "}
                {v.isKur3 ? (
                  <>
                  {" "}
                  <div className="anr" style={{display: "grid", gridTemplateColumns: "minmax(0, 1fr) 260px", gap: "28px"}}>
                    {" "}
                    <div style={{display: "flex", flexDirection: "column", gap: "16px"}}>
                      {" "}
                      <div>
                        <h1 style={{margin: "0", fontSize: "24px", fontWeight: "600", letterSpacing: "-0.01em"}}>
                          {"Kasa şifresini belirle"}
                        </h1>
                        <p style={{margin: "6px 0 0", fontSize: "14px", color: "#44546B"}}>
                          {"Kasayı her açtığında bu şifreyi soracağız."}
                        </p>
                      </div>
                      {" "}
                      <div>
                        <label className="lbl" htmlFor="p1">
                          {"Şifre"}
                        </label>
                        <input id="p1" className="in" type="password" value={v.p1} onChange={v.onP1} onKeyUp={v.onCaps} autoComplete="new-password" />
                      </div>
                      {" "}
                      {v.hasP1 ? (
                        <>
                        {" "}
                        <div style={{display: "flex", flexDirection: "column", gap: "6px"}}>
                          {" "}
                          <div style={{display: "flex", gap: "4px"}}>
                            {(v.meterSegs || []).map((m: any, i0: number) => (
                              <Fragment key={i0}>
                                <span style={{flex: "1", height: "6px", borderRadius: "3px", background: m.bg, transition: "background-color .25s"}} />
                              </Fragment>
                            ))}
                          </div>
                          {" "}
                          <div style={{display: "flex", justifyContent: "space-between", fontSize: "13px"}}>
                            <span style={{fontWeight: "600", color: v.meterC}}>
                              {v.meterL}
                            </span>
                            <span style={{color: "#5A6A80"}}>
                              {"Tahmini kırılma süresi: "}{v.meterT}
                            </span>
                          </div>
                          {" "}
                          <span style={{fontSize: "13px", color: "#44546B"}}>
                            {v.meterH}
                          </span>
                          {" "}
                        </div>
                        {" "}
                        </>
                      ) : null}
                      {" "}
                      <div>
                        <label className="lbl" htmlFor="p2">
                          {"Şifre (tekrar)"}
                        </label>
                        <input id="p2" className="in" type="password" value={v.p2} onChange={v.onP2} onKeyUp={v.onCaps} autoComplete="new-password" />
                      </div>
                      {" "}
                      {v.mismatch ? (
                        <>
                        <span style={{fontSize: "13px", color: "#A61B1B"}}>
                          {"İki şifre aynı değil."}
                        </span>
                        </>
                      ) : null}
                      {" "}
                      {v.caps ? (
                        <>
                        <span style={{display: "inline-flex", gap: "6px", alignItems: "center", fontSize: "13px", color: "#6B3A06"}}>
                          <svg className="ic ic16" viewBox="0 0 24 24" aria-hidden="true">
                            <path d={v.ic.alert} />
                          </svg>
                          {"Büyük harf kilidi açık."}
                        </span>
                        </>
                      ) : null}
                      {" "}
                    </div>
                    {" "}
                    <div className="card" style={{padding: "18px", alignSelf: "start", display: "flex", flexDirection: "column", gap: "12px", fontSize: "13px", color: "#26364D", lineHeight: "1.5"}}>
                      {" "}
                      <div style={{fontWeight: "600", color: "#0B1B33"}}>
                        {"İyi bir şifre"}
                      </div>
                      {" "}
                      <div style={{display: "flex", gap: "8px"}}>
                        <svg className="ic ic16" viewBox="0 0 24 24" style={{color: "#1D5BD8"}} aria-hidden="true">
                          <path d={v.ic.check} />
                        </svg>
                        {"4-5 kelimelik bir cümle, tek kelimeden çok daha güçlüdür."}
                      </div>
                      {" "}
                      <div style={{display: "flex", gap: "8px"}}>
                        <svg className="ic ic16" viewBox="0 0 24 24" style={{color: "#1D5BD8"}} aria-hidden="true">
                          <path d={v.ic.check} />
                        </svg>
                        {"Başka bir yerde kullandığın şifreyi seçme."}
                      </div>
                      {" "}
                      <div style={{display: "flex", gap: "8px"}}>
                        <svg className="ic ic16" viewBox="0 0 24 24" style={{color: "#1D5BD8"}} aria-hidden="true">
                          <path d={v.ic.check} />
                        </svg>
                        {"Şifre hiçbir yere gönderilmez; unutursan yalnızca kurtarma anahtarı açar."}
                      </div>
                      {" "}
                    </div>
                    {" "}
                  </div>
                  {" "}
                  </>
                ) : null}
                {" "}
                {v.isKur4 ? (
                  <>
                  {" "}
                  <div className="anr" style={{display: "flex", flexDirection: "column", gap: "16px"}}>
                    {" "}
                    <div>
                      <h1 style={{margin: "0", fontSize: "24px", fontWeight: "600", letterSpacing: "-0.01em"}}>
                        {"Kurtarma anahtarı"}
                      </h1>
                      <p style={{margin: "6px 0 0", fontSize: "14px", color: "#44546B"}}>
                        {"Şifreni unutursan kasayı yalnızca bu anahtar açar. Kâğıda yaz ve USB'den ayrı bir yerde sakla."}
                      </p>
                    </div>
                    {" "}
                    {v.recChoose ? (
                      <>
                      <div className="seg" role="radiogroup" aria-label="Kurtarma anahtarı" style={{alignSelf: "flex-start"}}>
                        {" "}
                        <button role="radio" aria-checked={v.recOnS} onClick={v.recYes} style={{background: v.recYesBg, color: v.recYesC}}>
                          {"Oluştur (önerilen)"}
                        </button>
                        {" "}
                        <button role="radio" aria-checked={v.recOffS} onClick={v.recNo} style={{background: v.recNoBg, color: v.recNoC}}>
                          {"Oluşturma"}
                        </button>
                        {" "}
                      </div>
                      </>
                    ) : null}
                    {" "}
                    {v.recPending ? (
                      <>
                      <div className="pop card" style={{display: "flex", gap: "12px", padding: "14px 16px", background: "#F7FAFF", borderColor: "#BFD0EA", fontSize: "13px", lineHeight: "1.5", color: "#26364D"}}>
                        <svg className="ic" viewBox="0 0 24 24" style={{color: "#1D5BD8"}} aria-hidden="true">
                          <path d={v.ic.key} />
                        </svg>
                        <span>
                          {"Anahtar, kasa oluşturulurken bu bilgisayarda üretilir ve hemen ardından gösterilir. Yazıp doğrulamadan kasa açılmaz."}
                        </span>
                      </div>
                      </>
                    ) : null}
                    {" "}
                    {v.recShown ? (
                      <>
                      {" "}
                      <div className="pop" style={{display: "flex", flexDirection: "column", gap: "14px"}}>
                        {" "}
                        <div className="card" style={{padding: "18px 20px", background: "#F7FAFF", borderColor: "#BFD0EA"}}>
                          {" "}
                          <div className="mono" style={{display: "grid", gridTemplateColumns: "repeat(7, minmax(0, 1fr))", gap: "10px 12px", fontSize: "15px"}}>
                            {" "}
                            {(v.keyGroups || []).map((kg: any, i0: number) => (
                              <Fragment key={i0}>
                                <span style={{display: "flex", flexDirection: "column", gap: "2px", padding: "8px 6px", borderRadius: "8px", background: kg.bg, textAlign: "center"}}>
                                  <span style={{fontSize: "10px", color: "#5A6A80"}}>
                                    {kg.no}
                                  </span>
                                  <span style={{color: kg.c, letterSpacing: "0.06em"}}>
                                    {kg.g}
                                  </span>
                                </span>
                              </Fragment>
                            ))}
                            {" "}
                          </div>
                          {" "}
                          <div style={{display: "flex", gap: "8px", marginTop: "14px"}}>
                            <button className="b bs bsm" onClick={v.copyKey}>
                              <svg className="ic ic16" viewBox="0 0 24 24" aria-hidden="true">
                                <path d={v.ic.copy} />
                              </svg>
                              {"Kopyala"}
                            </button>
                            <button className="b bs bsm" onClick={v.printKey}>
                              <svg className="ic ic16" viewBox="0 0 24 24" aria-hidden="true">
                                <path d={v.ic.print} />
                              </svg>
                              {"Yazdır"}
                            </button>
                            <button className="b bs bsm" onClick={v.saveKey}>
                              <svg className="ic ic16" viewBox="0 0 24 24" aria-hidden="true">
                                <path d={v.ic.download} />
                              </svg>
                              {"Dosyaya kaydet"}
                            </button>
                            <span style={{marginLeft: "auto", alignSelf: "center", fontSize: "12px", color: "#5A6A80"}}>
                              {"Son grup, yazım hatasını yakalayan denetim grubudur."}
                            </span>
                          </div>
                          {" "}
                        </div>
                        {" "}
                        <div>
                          <label className="lbl" htmlFor="rk">
                            {"Yazdığını doğrula: 6. grubu gir"}
                          </label>
                          <input id="rk" className="in mono" value={v.recIn} onChange={v.onRecIn} maxLength={4} style={{letterSpacing: "0.1em", textTransform: "uppercase", maxWidth: "160px"}} />
                        </div>
                        {" "}
                      </div>
                      {" "}
                      </>
                    ) : null}
                    {" "}
                    {v.recOff ? (
                      <>
                      {" "}
                      <div className="pop" style={{display: "flex", gap: "12px", padding: "14px 16px", borderRadius: "10px", background: "#FDF3E3", border: "1px solid #F2D8AE", color: "#6B3A06", fontSize: "13px", lineHeight: "1.5"}}>
                        <svg className="ic" viewBox="0 0 24 24" aria-hidden="true">
                          <path d={v.ic.alert} />
                        </svg>
                        <span>
                          <b>
                            {"Şifreni unutursan dosyalarını kimse açamaz, biz de."}
                          </b>
                          {" Kurtarma anahtarını sonra Güvenlik bölümünden de oluşturabilirsin."}
                        </span>
                      </div>
                      {" "}
                      </>
                    ) : null}
                    {" "}
                  </div>
                  {" "}
                  </>
                ) : null}
                {" "}
                {v.isKur5 ? (
                  <>
                  {" "}
                  <div className="anr" style={{display: "flex", flexDirection: "column", gap: "16px"}}>
                    {" "}
                    <div>
                      <h1 style={{margin: "0", fontSize: "24px", fontWeight: "600", letterSpacing: "-0.01em"}}>
                        {"Özet"}
                      </h1>
                      <p style={{margin: "6px 0 0", fontSize: "14px", color: "#44546B"}}>
                        {"Her şey doğruysa kasayı oluştur. Bu işlem birkaç saniye sürer."}
                      </p>
                    </div>
                    {" "}
                    <div className="card" style={{padding: "20px 22px"}}>
                      {" "}
                      <dl className="kv">
                        <dt>
                          {"USB bellek"}
                        </dt>
                        <dd>
                          {v.sumUsb}
                        </dd>
                        <dt>
                          {"Programlar"}
                        </dt>
                        <dd>
                          {v.progText}
                        </dd>
                        <dt>
                          {"Şifre"}
                        </dt>
                        <dd>
                          {v.sumPw}
                        </dd>
                        <dt>
                          {"Kurtarma anahtarı"}
                        </dt>
                        <dd>
                          {v.sumRec}
                        </dd>
                        <dt>
                          {"Şifreleme"}
                        </dt>
                        <dd>
                          {"XChaCha20-Poly1305, her dosyaya ayrı anahtar"}
                        </dd>
                        <dt>
                          {"Anahtar türetme"}
                        </dt>
                        <dd>
                          {"Argon2id · 256 MiB bellek · 3 tur"}
                        </dd>
                        <dt>
                          {"Yanlış şifre koruması"}
                        </dt>
                        <dd>
                          {"5 denemeden sonra 5 dk, sonra 10, 20, 40, en çok 60 dk bekleme"}
                        </dd>
                        <dt>
                          {"Otomatik kilit"}
                        </dt>
                        <dd>
                          {"10 dk işlem yoksa"}
                        </dd>
                      </dl>
                      {" "}
                    </div>
                    {" "}
                  </div>
                  {" "}
                  </>
                ) : null}
                {" "}
                {v.isKuruluyor ? (
                  <>
                  {" "}
                  <div className="anr" style={{display: "flex", flexDirection: "column", gap: "18px"}}>
                    {" "}
                    <div>
                      <h1 style={{margin: "0", fontSize: "24px", fontWeight: "600", letterSpacing: "-0.01em"}}>
                        {"Kasa oluşturuluyor…"}
                      </h1>
                      <p style={{margin: "6px 0 0", fontSize: "14px", color: "#44546B"}}>
                        {"USB belleği çıkarma."}
                      </p>
                    </div>
                    {" "}
                    <div className="bar" style={{height: "10px"}}>
                      <span className="stripe" style={{width: v.kPct, transition: "width .5s"}} />
                    </div>
                    {" "}
                    <div className="card" style={{padding: "6px 0"}}>
                      {" "}
                      {(v.kSteps || []).map((k: any, i0: number) => (
                        <Fragment key={i0}>
                          {" "}
                          <div style={{display: "flex", alignItems: "center", gap: "12px", padding: "12px 18px", fontSize: "14px", color: k.c}}>
                            {" "}
                            <span style={{width: "24px", height: "24px", flex: "none", display: "flex", alignItems: "center", justifyContent: "center"}}>
                              {" "}
                              {k.done ? (
                                <>
                                <span className="pop" style={{width: "22px", height: "22px", borderRadius: "50%", background: "#1D5BD8", color: "#fff", display: "flex", alignItems: "center", justifyContent: "center"}}>
                                  <svg className="ic" viewBox="0 0 24 24" aria-hidden="true" style={{width: "13px", height: "13px", strokeWidth: "2.6"}}>
                                    <path d={v.ic.check} />
                                  </svg>
                                </span>
                                </>
                              ) : null}
                              {" "}
                              {k.run ? (
                                <>
                                <span className="spin" style={{width: "18px", height: "18px", borderRadius: "50%", border: "2.5px solid #C7DAFD", borderTopColor: "#1D5BD8"}} />
                                </>
                              ) : null}
                              {" "}
                              {k.wait ? (
                                <>
                                <span style={{width: "8px", height: "8px", borderRadius: "50%", background: "#BFD0EA"}} />
                                </>
                              ) : null}
                              {" "}
                            </span>
                            {" "}
                            <span style={{flex: "1"}}>
                              {k.l}
                            </span>
                            <span className="mono" style={{fontSize: "12px", color: "#5A6A80"}}>
                              {k.d}
                            </span>
                            {" "}
                          </div>
                          {" "}
                        </Fragment>
                      ))}
                      {" "}
                    </div>
                    {" "}
                  </div>
                  {" "}
                  </>
                ) : null}
                {" "}
                {v.isKur6 ? (
                  <>
                  {" "}
                  <div className="anr" style={{display: "flex", flexDirection: "column", gap: "18px", alignItems: "flex-start"}}>
                    {" "}
                    <span className="pop" style={{width: "64px", height: "64px", borderRadius: "50%", background: "#1D5BD8", color: "#fff", display: "flex", alignItems: "center", justifyContent: "center", boxShadow: "0 0 0 10px #E3EDFF"}}>
                      <svg className="ic ic28" viewBox="0 0 24 24" aria-hidden="true" style={{strokeWidth: "2.4"}}>
                        <path d={v.ic.check} />
                      </svg>
                    </span>
                    {" "}
                    <div>
                      <h1 style={{margin: "0", fontSize: "26px", fontWeight: "600", letterSpacing: "-0.01em"}}>
                        {"Kasan hazır"}
                      </h1>
                      <p style={{margin: "6px 0 0", fontSize: "14px", color: "#44546B"}}>
                        {"Bundan sonra USB'yi taktığında Emanet klasöründeki programı açman yeterli."}
                      </p>
                    </div>
                    {" "}
                    <div className="card" style={{padding: "18px 20px", width: "100%", boxSizing: "border-box", display: "grid", gridTemplateColumns: "repeat(2, minmax(0, 1fr))", gap: "12px", fontSize: "13px"}}>
                      {" "}
                      <span style={{display: "flex", gap: "8px", alignItems: "center"}}>
                        <svg className="ic ic16" viewBox="0 0 24 24" style={{color: "#1D5BD8"}} aria-hidden="true">
                          <path d={v.ic.check} />
                        </svg>
                        {"Kasa "}{v.sumUsb}{" üzerinde"}
                      </span>
                      {" "}
                      <span style={{display: "flex", gap: "8px", alignItems: "center"}}>
                        <svg className="ic ic16" viewBox="0 0 24 24" style={{color: "#1D5BD8"}} aria-hidden="true">
                          <path d={v.ic.check} />
                        </svg>
                        {v.progDone}
                      </span>
                      {" "}
                      <span style={{display: "flex", gap: "8px", alignItems: "center"}}>
                        <svg className="ic ic16" viewBox="0 0 24 24" style={{color: "#1D5BD8"}} aria-hidden="true">
                          <path d={v.ic.check} />
                        </svg>
                        {v.recDone}
                      </span>
                      {" "}
                      <span style={{display: "flex", gap: "8px", alignItems: "center"}}>
                        <svg className="ic ic16" viewBox="0 0 24 24" style={{color: "#1D5BD8"}} aria-hidden="true">
                          <path d={v.ic.check} />
                        </svg>
                        {"BENİOKU.txt yazıldı"}
                      </span>
                      {" "}
                    </div>
                    {" "}
                  </div>
                  {" "}
                  </>
                ) : null}
                {" "}
                {v.showSetupNav ? (
                  <>
                  {" "}
                  <div style={{display: "flex", gap: "10px", marginTop: "auto", paddingTop: "8px"}}>
                    {" "}
                    {v.showBack ? (
                      <>
                      <button className="b bs" onClick={v.back}>
                        {"Geri"}
                      </button>
                      </>
                    ) : null}
                    {" "}
                    <button className="b bp" onClick={v.next} disabled={v.nextOff} style={{marginLeft: "auto", minWidth: "140px"}}>
                      {v.nextLabel}
                    </button>
                    {" "}
                  </div>
                  {" "}
                  </>
                ) : null}
                {" "}
              </div>
              {" "}
              </>
            ) : null}
            {" "}
            {v.isKilit ? (
              <>
              {" "}
              <div className="anr" style={{margin: "auto", width: "100%", maxWidth: "440px", boxSizing: "border-box", padding: "32px 24px", display: "flex", flexDirection: "column", gap: "22px"}}>
                {" "}
                <div style={{display: "inline-flex", alignSelf: "flex-start", alignItems: "center", gap: "8px", height: "30px", padding: "0 12px", borderRadius: "15px", background: "#E3EDFF", color: "#1749B0", fontSize: "12px", fontWeight: "600"}}>
                  <svg className="ic ic16" viewBox="0 0 24 24" aria-hidden="true">
                    <path d={v.ic.usb} />
                  </svg>
                  {v.usbName}{" · Emanet kasası"}
                </div>
                {" "}
                <div>
                  <h1 style={{margin: "0", fontSize: "28px", fontWeight: "600", letterSpacing: "-0.02em"}}>
                    {"Kasayı aç"}
                  </h1>
                  <p style={{margin: "6px 0 0", fontSize: "14px", color: "#44546B"}}>
                    {"Devam etmek için kasa şifreni gir."}
                  </p>
                </div>
                {" "}
                {v.notOpening ? (
                  <>
                  {" "}
                  <form onSubmit={v.submitPw} className={v.shakeCls} style={{display: "flex", flexDirection: "column", gap: "14px"}}>
                    {" "}
                    <div>
                      <label className="lbl" htmlFor="pw">
                        {"Şifre"}
                      </label>
                      {" "}
                      <div style={{display: "flex", gap: "8px"}}>
                        <input id="pw" className="in" autoFocus type={v.pwType} value={v.pw} onChange={v.onPw} onKeyUp={v.onCaps} autoComplete="current-password" style={{height: "46px", fontSize: "15px"}} />
                        <button type="button" className="b bs" onClick={v.togShow} aria-label={v.showLabel} style={{minHeight: "46px", padding: "0 12px"}}>
                          <svg className="ic" viewBox="0 0 24 24" aria-hidden="true">
                            <path d={v.showIcon} />
                          </svg>
                        </button>
                      </div>
                    </div>
                    {" "}
                    {v.caps ? (
                      <>
                      <span style={{display: "inline-flex", gap: "6px", alignItems: "center", fontSize: "13px", color: "#6B3A06"}}>
                        <svg className="ic ic16" viewBox="0 0 24 24" aria-hidden="true">
                          <path d={v.ic.alert} />
                        </svg>
                        {"Büyük harf kilidi açık."}
                      </span>
                      </>
                    ) : null}
                    {" "}
                    {v.hasErr ? (
                      <>
                      {" "}
                      <div role="alert" className="pop" style={{display: "flex", flexDirection: "column", gap: "8px", padding: "12px 14px", borderRadius: "10px", background: "#FDECEC", border: "1px solid #F0B8B3"}}>
                        {" "}
                        <span style={{fontSize: "13px", color: "#A61B1B", fontWeight: "500"}}>
                          {v.err}
                        </span>
                        {" "}
                        {v.showTries ? (
                          <>
                          <span style={{display: "flex", alignItems: "center", gap: "6px", fontSize: "12px", color: "#6B1A1A"}}>
                            {"Kalan deneme "}
                            {(v.tries || []).map((t: any, i0: number) => (
                              <Fragment key={i0}>
                                <span style={{width: "10px", height: "10px", borderRadius: "50%", background: t.bg}} />
                              </Fragment>
                            ))}
                          </span>
                          </>
                        ) : null}
                        {" "}
                      </div>
                      {" "}
                      </>
                    ) : null}
                    {" "}
                    <button type="submit" className="b bp" style={{minHeight: "46px", fontSize: "15px"}}>
                      {"Kasayı aç"}
                    </button>
                    {" "}
                  </form>
                  {" "}
                  </>
                ) : null}
                {" "}
                {v.isOpening ? (
                  <>
                  {" "}
                  <div className="card pop" style={{padding: "8px 0"}}>
                    {" "}
                    {(v.openSteps || []).map((o: any, i0: number) => (
                      <Fragment key={i0}>
                        {" "}
                        <div style={{display: "flex", alignItems: "center", gap: "12px", padding: "12px 18px", fontSize: "14px", color: o.c}}>
                          {" "}
                          <span style={{width: "22px", height: "22px", flex: "none", display: "flex", alignItems: "center", justifyContent: "center"}}>
                            {" "}
                            {o.done ? (
                              <>
                              <span className="pop" style={{width: "20px", height: "20px", borderRadius: "50%", background: "#1D5BD8", color: "#fff", display: "flex", alignItems: "center", justifyContent: "center"}}>
                                <svg className="ic" viewBox="0 0 24 24" aria-hidden="true" style={{width: "12px", height: "12px", strokeWidth: "2.6"}}>
                                  <path d={v.ic.check} />
                                </svg>
                              </span>
                              </>
                            ) : null}
                            {" "}
                            {o.run ? (
                              <>
                              <span className="spin" style={{width: "16px", height: "16px", borderRadius: "50%", border: "2.5px solid #C7DAFD", borderTopColor: "#1D5BD8"}} />
                              </>
                            ) : null}
                            {" "}
                            {o.wait ? (
                              <>
                              <span style={{width: "8px", height: "8px", borderRadius: "50%", background: "#BFD0EA"}} />
                              </>
                            ) : null}
                            {" "}
                          </span>
                          {o.l}
                        </div>
                        {" "}
                      </Fragment>
                    ))}
                    {" "}
                  </div>
                  {" "}
                  </>
                ) : null}
                {" "}
                <div style={{display: "flex", flexDirection: "column", gap: "8px", fontSize: "13px"}}>
                  <button className="lnk" onClick={v.goKurtar} style={{alignSelf: "flex-start"}}>
                    {"Şifremi unuttum, kurtarma anahtarıyla aç"}
                  </button>
                </div>
                {" "}
                <div style={{display: "flex", flexWrap: "wrap", gap: "8px 16px", paddingTop: "18px", borderTop: "1px solid #D8E3F3", fontSize: "12px", color: "#5A6A80"}}>
                  {" "}
                  <span style={{display: "inline-flex", gap: "6px", alignItems: "center"}}>
                    <svg className="ic ic16" viewBox="0 0 24 24" aria-hidden="true">
                      <path d={v.ic.wifiOff} />
                    </svg>
                    {"Çevrimdışı"}
                  </span>
                  {" "}
                  <span style={{display: "inline-flex", gap: "6px", alignItems: "center"}}>
                    <svg className="ic ic16" viewBox="0 0 24 24" aria-hidden="true">
                      <path d={v.ic.cpu} />
                    </svg>
                    {"Bu bilgisayara kurulum yok"}
                  </span>
                  {" "}
                  <span style={{display: "inline-flex", gap: "6px", alignItems: "center"}}>
                    <svg className="ic ic16" viewBox="0 0 24 24" aria-hidden="true">
                      <path d={v.ic.code} />
                    </svg>
                    {"Açık kaynak, AGPL-3.0"}
                  </span>
                  {" "}
                </div>
                {" "}
              </div>
              {" "}
              </>
            ) : null}
            {" "}
            {v.isKilitli ? (
              <>
              {" "}
              <div className="anr" style={{margin: "auto", width: "100%", maxWidth: "460px", boxSizing: "border-box", padding: "32px 24px", display: "flex", flexDirection: "column", gap: "22px", alignItems: "flex-start"}}>
                {" "}
                <div style={{position: "relative", width: "132px", height: "132px"}}>
                  {" "}
                  <svg width="132" height="132" viewBox="0 0 132 132" aria-hidden="true">
                    <circle cx="66" cy="66" r="56" fill="none" stroke="#D8E3F3" strokeWidth="8" />
                    <circle cx="66" cy="66" r="56" fill="none" stroke="#1D5BD8" strokeWidth="8" strokeLinecap="round" strokeDasharray="351.9" strokeDashoffset={v.ringOff} transform="rotate(-90 66 66)" style={{transition: "stroke-dashoffset 1s linear"}} />
                  </svg>
                  {" "}
                  <div style={{position: "absolute", inset: "0", display: "flex", flexDirection: "column", alignItems: "center", justifyContent: "center"}}>
                    <span className="mono" style={{fontSize: "26px", fontWeight: "500"}} role="timer" aria-live="off">
                      {v.countdown}
                    </span>
                    <span style={{fontSize: "11px", color: "#5A6A80"}}>
                      {"kalan süre"}
                    </span>
                  </div>
                  {" "}
                </div>
                {" "}
                <div>
                  <h1 style={{margin: "0", fontSize: "26px", fontWeight: "600", letterSpacing: "-0.02em"}}>
                    {"Çok fazla yanlış deneme"}
                  </h1>
                  <p style={{margin: "8px 0 0", fontSize: "14px", lineHeight: "1.6", color: "#44546B"}}>
                    {"Süre dolunca tekrar deneyebilirsin. Bir sonraki yanlış şifrede bekleme "}
                    <b>
                      {v.nextMin}{" dakikaya"}
                    </b>
                    {" çıkar."}
                  </p>
                </div>
                {" "}
                <div style={{display: "flex", flexDirection: "column", gap: "8px", width: "100%"}}>
                  {" "}
                  <span style={{fontSize: "12px", fontWeight: "600", color: "#5A6A80", textTransform: "uppercase", letterSpacing: "0.06em"}}>
                    {"Bekleme basamakları"}
                  </span>
                  {" "}
                  <div style={{display: "flex", gap: "6px"}}>
                    {(v.lvChips || []).map((l: any, i0: number) => (
                      <Fragment key={i0}>
                        <span style={{flex: "1", textAlign: "center", padding: "8px 0", borderRadius: "8px", fontSize: "13px", fontWeight: "600", background: l.bg, color: l.c, border: `1px solid ${l.bd}`}}>
                          {l.t}
                        </span>
                      </Fragment>
                    ))}
                  </div>
                  {" "}
                </div>
                {" "}
                <div style={{display: "flex", gap: "10px", padding: "12px 14px", borderRadius: "10px", background: "#fff", border: "1px solid #D8E3F3", fontSize: "13px", lineHeight: "1.5", color: "#44546B"}}>
                  <svg className="ic" viewBox="0 0 24 24" aria-hidden="true" style={{color: "#1D5BD8"}}>
                    <path d={v.ic.info} />
                  </svg>
                  <span>
                    {"Bu bekleme yalnızca uygulamayı kullananları yavaşlatır. Asıl koruma şifrenin gücü ve Argon2id'dir."}
                  </span>
                </div>
                {" "}
              </div>
              {" "}
              </>
            ) : null}
            {" "}
            {v.isKurtar ? (
              <>
              {" "}
              <div className="anr" style={{margin: "auto", width: "100%", maxWidth: "520px", boxSizing: "border-box", padding: "28px 24px", display: "flex", flexDirection: "column", gap: "16px"}}>
                {" "}
                <button className="lnk" onClick={v.jumpKilit} style={{alignSelf: "flex-start", display: "inline-flex", gap: "6px", alignItems: "center"}}>
                  <svg className="ic ic16" viewBox="0 0 24 24" aria-hidden="true">
                    <path d="M15 6l-6 6 6 6" />
                  </svg>
                  {"Kilit ekranına dön"}
                </button>
                {" "}
                <div>
                  <h1 style={{margin: "0", fontSize: "26px", fontWeight: "600", letterSpacing: "-0.02em"}}>
                    {"Kurtarma anahtarıyla aç"}
                  </h1>
                  <p style={{margin: "6px 0 0", fontSize: "14px", color: "#44546B"}}>
                    {"Anahtarı gir ve yeni bir şifre belirle. Dosyaların yeniden şifrelenmez, yalnızca kilit değişir."}
                  </p>
                </div>
                {" "}
                <div>
                  <label className="lbl" htmlFor="rkey">
                    {"Kurtarma anahtarı (14 grup)"}
                  </label>
                  <input id="rkey" className="in mono" value={v.rkIn} onChange={v.onRk} placeholder="7H2K-Q9XM-4TVD-…" style={{letterSpacing: "0.06em", textTransform: "uppercase"}} />
                  <span style={{display: "block", marginTop: "6px", fontSize: "12px", color: "#5A6A80"}}>
                    {v.rkHint}
                  </span>
                </div>
                {" "}
                <div>
                  <label className="lbl" htmlFor="np1">
                    {"Yeni şifre"}
                  </label>
                  <input id="np1" className="in" type="password" value={v.np1} onChange={v.onNp1} autoComplete="new-password" />
                </div>
                {" "}
                <div>
                  <label className="lbl" htmlFor="np2">
                    {"Yeni şifre (tekrar)"}
                  </label>
                  <input id="np2" className="in" type="password" value={v.np2} onChange={v.onNp2} autoComplete="new-password" />
                </div>
                {" "}
                {v.npMismatch ? (
                  <>
                  <span style={{fontSize: "13px", color: "#A61B1B"}}>
                    {"İki şifre aynı değil."}
                  </span>
                  </>
                ) : null}
                {" "}
                <button className="b bp" onClick={v.kurtarOk} disabled={v.kurtarOff}>
                  {"Şifreyi kaydet ve kasayı aç"}
                </button>
                {" "}
              </div>
              {" "}
              </>
            ) : null}
            {" "}
          </div>
          {" "}
          </>
        ) : null}
        {" "}
        {v.appMode ? (
          <>
          {" "}
          <aside style={{width: "248px", flex: "none", background: "#0A1F44", color: "#fff", display: "flex", flexDirection: "column", gap: "18px", padding: "18px 12px 16px", boxSizing: "border-box", overflow: "auto"}}>
            {" "}
            <div style={{display: "flex", alignItems: "center", gap: "12px", padding: "0 8px"}}>
              {" "}
              <span style={{width: "38px", height: "38px", flex: "none", borderRadius: "10px", background: "#163A73", display: "flex", alignItems: "center", justifyContent: "center", color: "#7FA8F5"}}>
                <svg className="ic ic22" viewBox="0 0 24 24" aria-hidden="true">
                  <path d={v.ic.vault} />
                </svg>
              </span>
              {" "}
              <div style={{minWidth: "0"}}>
                <div style={{fontSize: "15px", fontWeight: "600"}}>
                  {"Kişisel kasa"}
                </div>
                <div style={{fontSize: "12px", color: "#9FB6DD"}}>
                  {v.totalFilesText}{" · "}{v.kasaSize}
                </div>
              </div>
              {" "}
            </div>
            {" "}
            <nav aria-label="Bölümler" style={{display: "flex", flexDirection: "column", gap: "2px"}}>
              {" "}
              {(v.navs || []).map((n: any, i0: number) => (
                <Fragment key={i0}>
                  {" "}
                  <button className="nav" onClick={n.go} aria-current={n.cur} style={{background: n.bg, color: n.c, boxShadow: n.sh}}>
                    {" "}
                    <svg className="ic" viewBox="0 0 24 24" aria-hidden="true">
                      <path d={n.ic} />
                    </svg>
                    {" "}
                    <span style={{flex: "1"}}>
                      {n.l}
                    </span>
                    {" "}
                    {n.hasBadge ? (
                      <>
                      <span style={{minWidth: "22px", height: "20px", padding: "0 6px", boxSizing: "border-box", borderRadius: "10px", fontSize: "11px", fontWeight: "600", display: "inline-flex", alignItems: "center", justifyContent: "center", background: n.bBg, color: n.bC}}>
                        {n.badge}
                      </span>
                      </>
                    ) : null}
                    {" "}
                  </button>
                  {" "}
                </Fragment>
              ))}
              {" "}
            </nav>
            {" "}
            <div style={{marginTop: "auto", display: "flex", flexDirection: "column", gap: "12px"}}>
              {" "}
              <div style={{background: "#102B57", border: "1px solid #1C3E75", borderRadius: "10px", padding: "14px", display: "flex", flexDirection: "column", gap: "10px"}}>
                {" "}
                <div style={{display: "flex", alignItems: "center", gap: "8px", fontSize: "13px", fontWeight: "600"}}>
                  <svg className="ic ic16" viewBox="0 0 24 24" aria-hidden="true" style={{color: "#7FA8F5"}}>
                    <path d={v.ic.usb} />
                  </svg>
                  {v.usbName}
                  <span style={{marginLeft: "auto", fontSize: "11px", fontWeight: "500", color: "#9FB6DD"}}>
                    {v.usbFs}
                  </span>
                </div>
                {" "}
                <div style={{height: "6px", borderRadius: "3px", background: "#1C3E75", overflow: "hidden", display: "flex"}}>
                  <span className="grow" style={{width: v.usbKasaW, background: "#7FA8F5"}} />
                  <span className="grow" style={{width: v.usbOtherW, background: "#4C6FA8"}} />
                </div>
                {" "}
                <div style={{display: "flex", justifyContent: "space-between", fontSize: "11px", color: "#9FB6DD"}}>
                  <span>
                    {v.usbFree}{" boş"}
                  </span>
                  <span>
                    {v.usbTotalText}
                  </span>
                </div>
                {" "}
                <button className="b bo bsm" onClick={v.eject} style={{minHeight: "32px", fontSize: "12px"}}>
                  <svg className="ic ic16" viewBox="0 0 24 24" aria-hidden="true">
                    <path d={v.ic.eject} />
                  </svg>
                  {"Kilitle ve güvenle çıkar"}
                </button>
                {" "}
              </div>
              {" "}
              <button className="b bp" onClick={v.lockNow} style={{width: "100%"}}>
                <svg className="ic" viewBox="0 0 24 24" aria-hidden="true">
                  <path d={v.ic.lock} />
                </svg>
                {"Kasayı kilitle"}
              </button>
              {" "}
            </div>
            {" "}
          </aside>
          {" "}
          <main style={{flex: "1 1 0", minWidth: "0", display: "flex", flexDirection: "column"}}>
            {" "}
            <header style={{height: "68px", flex: "none", display: "flex", alignItems: "center", gap: "16px", padding: "0 24px", background: "#fff", borderBottom: "1px solid #D8E3F3"}}>
              {" "}
              <div style={{minWidth: "0"}}>
                <h1 style={{margin: "0", fontSize: "19px", fontWeight: "600", letterSpacing: "-0.01em"}}>
                  {v.pageTitle}
                </h1>
                <div style={{fontSize: "13px", color: "#5A6A80", whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis"}}>
                  {v.pageSub}
                </div>
              </div>
              {" "}
              <div style={{marginLeft: "auto", position: "relative", width: "300px", maxWidth: "40%"}}>
                {" "}
                <svg className="ic" viewBox="0 0 24 24" aria-hidden="true" style={{position: "absolute", left: "12px", top: "11px", color: "#5A6A80"}}>
                  <path d={v.ic.search} />
                </svg>
                {" "}
                <label htmlFor="q" style={{position: "absolute", width: "1px", height: "1px", overflow: "hidden", clip: "rect(0 0 0 0)"}}>
                  {"Kasada ara"}
                </label>
                {" "}
                <input id="q" className="in" value={v.q} onChange={v.onQ} placeholder="Kasada ara" style={{paddingLeft: "38px", background: "#F3F7FD", borderColor: "#D8E3F3"}} />
                {" "}
              </div>
              {" "}
              <button className="b bp" onClick={v.addFiles}>
                <svg className="ic" viewBox="0 0 24 24" aria-hidden="true">
                  <path d={v.ic.plus} />
                </svg>
                {"Dosya ekle"}
              </button>
              {" "}
            </header>
            {" "}
            <div style={{flex: "1 1 0", minHeight: "0", overflow: "auto", position: "relative"}}>
              {" "}
              {v.isGenel ? (
                <>
                {" "}
                <div style={{padding: "22px 24px 28px", display: "flex", flexDirection: "column", gap: "16px"}}>
                  {" "}
                  <div style={{display: "grid", gridTemplateColumns: "repeat(3, minmax(0, 1fr))", gap: "16px"}}>
                    {" "}
                    <div className="an" style={{gridColumn: "span 2", position: "relative", overflow: "hidden", borderRadius: "14px", background: "#0F2E66", color: "#fff", padding: "24px 26px", display: "flex", flexDirection: "column", gap: "14px", minHeight: "196px", boxSizing: "border-box"}}>
                      {" "}
                      <svg width="360" height="360" viewBox="0 0 360 360" fill="none" aria-hidden="true" style={{position: "absolute", right: "-90px", top: "-80px", animation: "spin 80s linear infinite"}}>
                        <circle cx="180" cy="180" r="170" stroke="#1F4A92" />
                        <circle cx="180" cy="180" r="125" stroke="#1F4A92" strokeDasharray="4 9" />
                        <circle cx="180" cy="180" r="80" stroke="#2B5CAE" />
                        <path d="M180 100a80 80 0 0 1 80 80" stroke="#7FA8F5" strokeWidth="2" strokeLinecap="round" />
                      </svg>
                      {" "}
                      <span style={{position: "relative", alignSelf: "flex-start", display: "inline-flex", alignItems: "center", gap: "8px", height: "26px", padding: "0 12px", borderRadius: "13px", background: "#1D5BD8", fontSize: "12px", fontWeight: "600"}}>
                        <svg className="ic ic16" viewBox="0 0 24 24" aria-hidden="true">
                          <path d={v.ic.unlock} />
                        </svg>
                        {"Kasa açık"}
                      </span>
                      {" "}
                      <div style={{position: "relative", fontSize: "24px", fontWeight: "600", letterSpacing: "-0.02em", maxWidth: "440px"}}>
                        {"Dosyaların şifreli ve yerinde."}
                      </div>
                      {" "}
                      <div style={{position: "relative", fontSize: "14px", lineHeight: "1.55", color: "#CFDCF2", maxWidth: "470px"}}>
                        {"Anahtarlar yalnızca bu bilgisayarın belleğinde duruyor. "}
                        <span className="mono" style={{color: "#fff"}}>
                          {v.idleText}
                        </span>
                        {" boyunca işlem yapmazsan kasa kendiliğinden kilitlenir."}
                      </div>
                      {" "}
                      <div style={{position: "relative", display: "flex", flexWrap: "wrap", gap: "8px", fontSize: "12px", color: "#CFDCF2"}}>
                        {" "}
                        <span style={{padding: "5px 10px", borderRadius: "6px", background: "#163A73"}}>
                          {"Açılış: "}{v.acilisZaman}
                        </span>
                        {" "}
                        <span style={{padding: "5px 10px", borderRadius: "6px", background: "#163A73"}}>
                          {"Bu bilgisayar: "}{v.sistemAdi}
                        </span>
                        {" "}
                        <span style={{padding: "5px 10px", borderRadius: "6px", background: "#163A73"}}>
                          {"Kilit politikası: "}{v.esik}{" deneme"}
                        </span>
                        {" "}
                      </div>
                      {" "}
                      <div style={{position: "relative", display: "flex", gap: "10px", marginTop: "auto"}}>
                        <button className="b bw bsm" onClick={v.addFiles}>
                          <svg className="ic ic16" viewBox="0 0 24 24" aria-hidden="true">
                            <path d={v.ic.plus} />
                          </svg>
                          {"Dosya ekle"}
                        </button>
                        <button className="b bo bsm" onClick={v.goDosya}>
                          {"Dosyalara git"}
                        </button>
                        <button className="b bo bsm" onClick={v.lockNow}>
                          <svg className="ic ic16" viewBox="0 0 24 24" aria-hidden="true">
                            <path d={v.ic.lock} />
                          </svg>
                          {"Kilitle"}
                        </button>
                      </div>
                      {" "}
                    </div>
                    {" "}
                    <div className="card an" style={{padding: "20px", display: "flex", flexDirection: "column", alignItems: "center", gap: "10px", animationDelay: "60ms"}}>
                      {" "}
                      <div style={{alignSelf: "stretch", display: "flex", justifyContent: "space-between", alignItems: "center"}}>
                        <h2 className="ct">
                          {"Güvenlik durumu"}
                        </h2>
                        <button className="lnk" onClick={v.goGuvenlik}>
                          {"Ayrıntılar"}
                        </button>
                      </div>
                      {" "}
                      <div style={{position: "relative", width: "128px", height: "128px"}}>
                        {" "}
                        <svg width="128" height="128" viewBox="0 0 128 128" aria-hidden="true">
                          <defs>
                            <mask id="gostergeMaske">
                              <circle cx="64" cy="64" r="54" fill="none" stroke="#ffffff" strokeWidth="14" strokeDasharray="339.3" transform="rotate(-90 64 64)" style={{strokeDashoffset: v.gaugeOff, animation: "gauge 1.2s cubic-bezier(.2,.8,.2,1) both", transition: "stroke-dashoffset .6s"}} />
                            </mask>
                          </defs>
                          <circle cx="64" cy="64" r="54" fill="none" stroke="#E3EDFF" strokeWidth="10" strokeDasharray="41.47 7" transform="rotate(-90 64 64)" />
                          <circle cx="64" cy="64" r="54" fill="none" stroke="#1D5BD8" strokeWidth="10" strokeDasharray="41.47 7" transform="rotate(-90 64 64)" mask="url(#gostergeMaske)" />
                          <circle cx="64" cy="64" r="40" fill="none" stroke="#E3EDFF" strokeDasharray="2 5" />
                        </svg>
                        {" "}
                        <div style={{position: "absolute", inset: "0", display: "flex", flexDirection: "column", alignItems: "center", justifyContent: "center"}}>
                          <span style={{fontSize: "28px", fontWeight: "700", letterSpacing: "-0.02em"}}>
                            {v.okCount}
                            <span style={{fontSize: "16px", color: "#5A6A80", fontWeight: "500"}}>
                              {"/7"}
                            </span>
                          </span>
                          <span style={{fontSize: "11px", color: "#5A6A80"}}>
                            {"kontrol tamam"}
                          </span>
                        </div>
                        {" "}
                      </div>
                      {" "}
                      <span style={{fontSize: "13px", color: "#44546B", textAlign: "center"}}>
                        {v.gaugeNote}
                      </span>
                      {" "}
                    </div>
                    {" "}
                  </div>
                  {" "}
                  <div style={{display: "grid", gridTemplateColumns: "repeat(4, minmax(0, 1fr))", gap: "16px"}}>
                    {" "}
                    {(v.tiles || []).map((t: any, i0: number) => (
                      <Fragment key={i0}>
                        {" "}
                        <div className="card an" style={{padding: "16px 18px", display: "flex", flexDirection: "column", gap: "10px", animationDelay: t.dl}}>
                          {" "}
                          <span style={{width: "36px", height: "36px", borderRadius: "9px", background: "#E3EDFF", color: "#1D5BD8", display: "flex", alignItems: "center", justifyContent: "center"}}>
                            <svg className="ic" viewBox="0 0 24 24" aria-hidden="true">
                              <path d={t.ic} />
                            </svg>
                          </span>
                          {" "}
                          <div>
                            <div style={{fontSize: "24px", fontWeight: "700", letterSpacing: "-0.02em"}}>
                              {t.v}
                            </div>
                            <div style={{fontSize: "13px", fontWeight: "500", color: "#26364D"}}>
                              {t.l}
                            </div>
                          </div>
                          {" "}
                          <div style={{fontSize: "12px", color: "#5A6A80"}}>
                            {t.s}
                          </div>
                          {" "}
                        </div>
                        {" "}
                      </Fragment>
                    ))}
                    {" "}
                  </div>
                  {" "}
                  <div style={{display: "grid", gridTemplateColumns: "minmax(0, 1.15fr) minmax(0, 1fr)", gap: "16px"}}>
                    {" "}
                    <div className="card an" style={{padding: "20px", display: "flex", flexDirection: "column", gap: "16px", animationDelay: "120ms"}}>
                      {" "}
                      <div>
                        <h2 className="ct">
                          {"Depolama"}
                        </h2>
                        <p className="cs">
                          {v.usbName}{" · "}{v.usbTotalText}{" · "}{v.usbFs}
                        </p>
                      </div>
                      {" "}
                      <div style={{display: "flex", flexDirection: "column", gap: "8px"}}>
                        {" "}
                        <div style={{height: "14px", borderRadius: "7px", background: "#EDF2FA", overflow: "hidden", display: "flex"}}>
                          <span className="grow" style={{width: v.usbKasaW, background: "#1D5BD8"}} />
                          <span className="grow" style={{width: v.usbOtherW, background: "#9DB8E3", animationDelay: ".15s"}} />
                        </div>
                        {" "}
                        <div style={{display: "flex", flexWrap: "wrap", gap: "6px 18px", fontSize: "12px", color: "#44546B"}}>
                          <span style={{display: "inline-flex", gap: "6px", alignItems: "center"}}>
                            <span style={{width: "10px", height: "10px", borderRadius: "3px", background: "#1D5BD8"}} />
                            {"Kasa ve programlar "}{v.kasaSizeAll}
                          </span>
                          <span style={{display: "inline-flex", gap: "6px", alignItems: "center"}}>
                            <span style={{width: "10px", height: "10px", borderRadius: "3px", background: "#9DB8E3"}} />
                            {"USB'deki diğer dosyalar "}{v.usbOtherText}
                          </span>
                          <span style={{display: "inline-flex", gap: "6px", alignItems: "center"}}>
                            <span style={{width: "10px", height: "10px", borderRadius: "3px", background: "#EDF2FA", border: "1px solid #D8E3F3", boxSizing: "border-box"}} />
                            {"Boş "}{v.usbFree}
                          </span>
                        </div>
                        {" "}
                      </div>
                      {" "}
                      <div style={{borderTop: "1px solid #EDF2FA", paddingTop: "14px", display: "flex", flexDirection: "column", gap: "10px"}}>
                        {" "}
                        <div style={{fontSize: "13px", fontWeight: "600"}}>
                          {"Kasadaki dosyalar, türe göre"}
                        </div>
                        {" "}
                        <div style={{height: "10px", borderRadius: "5px", background: "#EDF2FA", overflow: "hidden", display: "flex"}}>
                          {(v.kinds || []).map((k: any, i0: number) => (
                            <Fragment key={i0}>
                              <span className="grow" style={{width: k.w, background: k.col, animationDelay: k.dl}} />
                            </Fragment>
                          ))}
                        </div>
                        {" "}
                        {(v.kinds || []).map((k: any, i0: number) => (
                          <Fragment key={i0}>
                            {" "}
                            <div style={{display: "grid", gridTemplateColumns: "14px minmax(0, 1fr) 70px 70px 44px", gap: "10px", alignItems: "center", fontSize: "13px"}}>
                              <span style={{width: "10px", height: "10px", borderRadius: "3px", background: k.col}} />
                              <span>
                                {k.l}
                              </span>
                              <span style={{color: "#5A6A80", textAlign: "right"}}>
                                {k.n}
                              </span>
                              <span style={{textAlign: "right", fontWeight: "500"}}>
                                {k.s}
                              </span>
                              <span style={{textAlign: "right", color: "#5A6A80"}}>
                                {k.p}
                              </span>
                            </div>
                            {" "}
                          </Fragment>
                        ))}
                        {" "}
                      </div>
                      {" "}
                    </div>
                    {" "}
                    <div className="card an" style={{display: "flex", flexDirection: "column", animationDelay: "160ms"}}>
                      {" "}
                      <div style={{padding: "20px 20px 8px"}}>
                        <h2 className="ct">
                          {"Güvenlik kontrolleri"}
                        </h2>
                        <p className="cs">
                          {"Emanet bunları her açılışta denetler."}
                        </p>
                      </div>
                      {" "}
                      {(v.checks || []).map((c: any, i0: number) => (
                        <Fragment key={i0}>
                          {" "}
                          <div style={{display: "flex", alignItems: "center", gap: "12px", padding: "10px 20px", borderTop: "1px solid #EDF2FA"}}>
                            {" "}
                            <span style={{width: "28px", height: "28px", flex: "none", borderRadius: "50%", display: "flex", alignItems: "center", justifyContent: "center", background: c.bg, color: c.fg}}>
                              <svg className="ic ic16" viewBox="0 0 24 24" aria-hidden="true">
                                <path d={c.ic} />
                              </svg>
                            </span>
                            {" "}
                            <span style={{flex: "1", minWidth: "0"}}>
                              <span style={{display: "block", fontSize: "13px", fontWeight: "600"}}>
                                {c.t}
                              </span>
                              <span style={{display: "block", fontSize: "12px", color: "#5A6A80"}}>
                                {c.d}
                              </span>
                            </span>
                            {" "}
                            {c.hasAct ? (
                              <>
                              <button className="b bs bsm" onClick={c.act} style={{minHeight: "30px", fontSize: "12px"}}>
                                {c.al}
                              </button>
                              </>
                            ) : null}
                            {" "}
                          </div>
                          {" "}
                        </Fragment>
                      ))}
                      {" "}
                    </div>
                    {" "}
                  </div>
                  {" "}
                  <div style={{display: "grid", gridTemplateColumns: "minmax(0, 1.15fr) minmax(0, 1fr)", gap: "16px"}}>
                    {" "}
                    <div className="card an" style={{display: "flex", flexDirection: "column", animationDelay: "200ms"}}>
                      {" "}
                      <div style={{padding: "20px 20px 8px", display: "flex", justifyContent: "space-between", alignItems: "center"}}>
                        <div>
                          <h2 className="ct">
                            {"Son etkinlik"}
                          </h2>
                          <p className="cs">
                            {"Kayıt kasanın içinde, şifreli tutulur."}
                          </p>
                        </div>
                        <button className="lnk" onClick={v.goEtkinlik}>
                          {"Tümünü gör"}
                        </button>
                      </div>
                      {" "}
                      {(v.recentLog || []).map((e: any, i0: number) => (
                        <Fragment key={i0}>
                          {" "}
                          <div style={{display: "flex", alignItems: "center", gap: "12px", padding: "10px 20px", borderTop: "1px solid #EDF2FA"}}>
                            {" "}
                            <span style={{width: "30px", height: "30px", flex: "none", borderRadius: "8px", display: "flex", alignItems: "center", justifyContent: "center", background: e.bg, color: e.fg}}>
                              <svg className="ic ic16" viewBox="0 0 24 24" aria-hidden="true">
                                <path d={e.ic} />
                              </svg>
                            </span>
                            {" "}
                            <span style={{flex: "1", minWidth: "0"}}>
                              <span style={{display: "block", fontSize: "13px", fontWeight: "600"}}>
                                {e.ev}
                              </span>
                              <span style={{display: "block", fontSize: "12px", color: "#5A6A80", whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis"}}>
                                {e.det}
                              </span>
                            </span>
                            {" "}
                            <span style={{fontSize: "12px", color: "#5A6A80", whiteSpace: "nowrap"}}>
                              {e.t}
                            </span>
                            {" "}
                          </div>
                          {" "}
                        </Fragment>
                      ))}
                      {" "}
                    </div>
                    {" "}
                    <div className="card an" style={{padding: "20px", display: "flex", flexDirection: "column", gap: "16px", animationDelay: "240ms"}}>
                      {" "}
                      <div>
                        <h2 className="ct">
                          {"Şifreleme ayrıntıları"}
                        </h2>
                        <p className="cs">
                          {"Bu kasada kullanılan yöntemler"}
                        </p>
                      </div>
                      {" "}
                      <dl className="kv">
                        <dt>
                          {"Şifreleme"}
                        </dt>
                        <dd>
                          {"XChaCha20-Poly1305"}
                        </dd>
                        <dt>
                          {"Anahtar türetme"}
                        </dt>
                        <dd>
                          {"Argon2id · "}{v.kdfMem}{" · "}{v.kdfTur}{" tur"}
                        </dd>
                        <dt>
                          {"Açılış süresi"}
                        </dt>
                        <dd>
                          {v.kdfTime}
                        </dd>
                        <dt>
                          {"Dosya anahtarları"}
                        </dt>
                        <dd>
                          {"Her dosyaya ayrı"}
                        </dd>
                        <dt>
                          {"Dosya adları"}
                        </dt>
                        <dd>
                          {"Şifreli, diskte görünmez"}
                        </dd>
                        <dt>
                          {"Dosya biçimi"}
                        </dt>
                        <dd>
                          {".mkc · biçim sürümü 1"}
                        </dd>
                        <dt>
                          {"Kasa kimliği"}
                        </dt>
                        <dd className="mono" style={{fontSize: "12px"}}>
                          {v.kasaKimlik}
                        </dd>
                        <dt>
                          {"Ağ erişimi"}
                        </dt>
                        <dd>
                          {"Yok, tamamen çevrimdışı"}
                        </dd>
                      </dl>
                      {" "}
                    </div>
                    {" "}
                  </div>
                  {" "}
                </div>
                {" "}
                </>
              ) : null}
              {" "}
              {v.isDosya ? (
                <>
                {" "}
                <div style={{height: "100%", display: "flex", minHeight: "0"}}>
                  {" "}
                  <div style={{width: "214px", flex: "none", borderRight: "1px solid #D8E3F3", background: "#F7FAFE", overflow: "auto", padding: "14px 10px", boxSizing: "border-box", display: "flex", flexDirection: "column", gap: "2px"}}>
                    {" "}
                    <div style={{fontSize: "11px", fontWeight: "600", color: "#5A6A80", textTransform: "uppercase", letterSpacing: "0.06em", padding: "0 8px 8px"}}>
                      {"Klasörler"}
                    </div>
                    {" "}
                    {(v.tree || []).map((tr: any, i0: number) => (
                      <Fragment key={i0}>
                        {" "}
                        <button className="tree" onClick={tr.pick} aria-current={tr.cur} style={{paddingLeft: tr.pad, background: tr.bg, color: tr.c, fontWeight: tr.fw}}>
                          {" "}
                          <svg className="ic ic16" viewBox="0 0 24 24" aria-hidden="true" style={{color: tr.icC}}>
                            <path d={tr.ic} />
                          </svg>
                          {" "}
                          <span style={{flex: "1", minWidth: "0", whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis", textAlign: "left"}}>
                            {tr.n}
                          </span>
                          {" "}
                          <span style={{fontSize: "11px", color: "#5A6A80"}}>
                            {tr.cnt}
                          </span>
                          {" "}
                        </button>
                        {" "}
                      </Fragment>
                    ))}
                    {" "}
                    <div style={{marginTop: "auto", padding: "14px 8px 4px", fontSize: "12px", color: "#5A6A80", lineHeight: "1.5"}}>
                      {"Klasör adları da şifrelidir; USB'de yalnızca .mkc dosyaları görünür."}
                    </div>
                    {" "}
                  </div>
                  {" "}
                  <div onDragOver={v.onDragOver} onDragLeave={v.onDragLeave} onDrop={v.onDrop} style={{flex: "1 1 0", minWidth: "0", display: "flex", flexDirection: "column", position: "relative", background: "#fff"}}>
                    {" "}
                    <div style={{display: "flex", flexDirection: "column", gap: "10px", padding: "12px 16px", borderBottom: "1px solid #D8E3F3"}}>
                      {" "}
                      <div style={{display: "flex", alignItems: "center", gap: "8px", minHeight: "32px"}}>
                        {" "}
                        <nav aria-label="Konum" style={{display: "flex", alignItems: "center", gap: "2px", flex: "1", minWidth: "0", overflow: "hidden"}}>
                          {" "}
                          {(v.crumbs || []).map((cr: any, i0: number) => (
                            <Fragment key={i0}>
                              {" "}
                              {cr.sep ? (
                                <>
                                <svg className="ic ic16" viewBox="0 0 24 24" aria-hidden="true" style={{color: "#8A9AB0"}}>
                                  <path d={v.ic.chev} />
                                </svg>
                                </>
                              ) : null}
                              {" "}
                              <button className="crumb" onClick={cr.go} style={{fontWeight: cr.fw, color: cr.c}}>
                                {cr.n}
                              </button>
                              {" "}
                            </Fragment>
                          ))}
                          {" "}
                        </nav>
                        {" "}
                        <div className="seg" role="radiogroup" aria-label="Görünüm">
                          {" "}
                          <button role="radio" aria-checked={v.vListS} aria-label="Liste" onClick={v.vList} style={{background: v.vListBg, color: v.vListC, padding: "0 10px"}}>
                            <svg className="ic ic16" viewBox="0 0 24 24" aria-hidden="true">
                              <path d={v.ic.list} />
                            </svg>
                          </button>
                          {" "}
                          <button role="radio" aria-checked={v.vGridS} aria-label="Izgara" onClick={v.vGrid} style={{background: v.vGridBg, color: v.vGridC, padding: "0 10px"}}>
                            <svg className="ic ic16" viewBox="0 0 24 24" aria-hidden="true">
                              <path d={v.ic.gridv} />
                            </svg>
                          </button>
                          {" "}
                        </div>
                        {" "}
                        <label htmlFor="sort" style={{position: "absolute", width: "1px", height: "1px", overflow: "hidden", clip: "rect(0 0 0 0)"}}>
                          {"Sırala"}
                        </label>
                        {" "}
                        <select id="sort" className="in" value={v.sort} onChange={v.onSort} style={{width: "136px", height: "36px", fontSize: "13px", padding: "0 8px"}}>
                          <option value="ad">
                            {"Ada göre"}
                          </option>
                          <option value="tarih">
                            {"Tarihe göre"}
                          </option>
                          <option value="boyut">
                            {"Boyuta göre"}
                          </option>
                          <option value="tur">
                            {"Türe göre"}
                          </option>
                        </select>
                        {" "}
                      </div>
                      {" "}
                      <div style={{display: "flex", alignItems: "center", gap: "6px", flexWrap: "wrap"}}>
                        {" "}
                        <button className="b bp bsm" onClick={v.addFiles}>
                          <svg className="ic ic16" viewBox="0 0 24 24" aria-hidden="true">
                            <path d={v.ic.upload} />
                          </svg>
                          {"Dosya ekle"}
                        </button>
                        {" "}
                        <button className="b bs bsm" onClick={v.addFolder}>
                          <svg className="ic ic16" viewBox="0 0 24 24" aria-hidden="true">
                            <path d={v.ic.folderUp} />
                          </svg>
                          {"Klasör ekle"}
                        </button>
                        {" "}
                        <button className="b bs bsm" onClick={v.dlgNewDir}>
                          <svg className="ic ic16" viewBox="0 0 24 24" aria-hidden="true">
                            <path d={v.ic.folderPlus} />
                          </svg>
                          {"Yeni klasör"}
                        </button>
                        {" "}
                        <span aria-hidden="true" style={{width: "1px", height: "24px", background: "#D8E3F3", margin: "0 4px"}} />
                        {" "}
                        <button className="ib" onClick={v.openSel} disabled={v.openOff} aria-label="Aç" title="Aç">
                          <svg className="ic" viewBox="0 0 24 24" aria-hidden="true">
                            <path d={v.ic.eye} />
                          </svg>
                        </button>
                        {" "}
                        <button className="ib" onClick={v.exportSel} disabled={v.noSel} aria-label="Dışa aktar" title="Dışa aktar">
                          <svg className="ic" viewBox="0 0 24 24" aria-hidden="true">
                            <path d={v.ic.download} />
                          </svg>
                        </button>
                        {" "}
                        <button className="ib" onClick={v.moveSel} disabled={v.noSel} aria-label="Taşı" title="Taşı">
                          <svg className="ic" viewBox="0 0 24 24" aria-hidden="true">
                            <path d={v.ic.move} />
                          </svg>
                        </button>
                        {" "}
                        <button className="ib" onClick={v.renameSel} disabled={v.notOne} aria-label="Yeniden adlandır" title="Yeniden adlandır">
                          <svg className="ic" viewBox="0 0 24 24" aria-hidden="true">
                            <path d={v.ic.pencil} />
                          </svg>
                        </button>
                        {" "}
                        <button className="ib ibd" onClick={v.deleteSel} disabled={v.noSel} aria-label="Sil" title="Sil">
                          <svg className="ic" viewBox="0 0 24 24" aria-hidden="true">
                            <path d={v.ic.trash} />
                          </svg>
                        </button>
                        {" "}
                        <div style={{marginLeft: "auto", display: "flex", gap: "6px"}}>
                          {" "}
                          {(v.filts || []).map((fl: any, i0: number) => (
                            <Fragment key={i0}>
                              <button className="chip" onClick={fl.pick} aria-pressed={fl.on} style={{background: fl.bg, color: fl.c, borderColor: fl.bd}}>
                                {fl.l}
                              </button>
                            </Fragment>
                          ))}
                          {" "}
                        </div>
                        {" "}
                      </div>
                      {" "}
                    </div>
                    {" "}
                    {v.showBanner ? (
                      <>
                      {" "}
                      <div className="pop" style={{display: "flex", alignItems: "center", gap: "12px", margin: "12px 16px 0", padding: "10px 14px", borderRadius: "10px", background: "#EEF4FF", border: "1px solid #C7DAFD", fontSize: "13px", color: "#1E3560"}}>
                        {" "}
                        <svg className="ic" viewBox="0 0 24 24" aria-hidden="true" style={{color: "#1D5BD8"}}>
                          <path d={v.ic.info} />
                        </svg>
                        {" "}
                        <span style={{flex: "1"}}>
                          <b>
                            {v.partialTitle}
                          </b>
                          {" "}{v.partialText}
                        </span>
                        {" "}
                        <button className="b bp bsm" onClick={v.bannerAdd} style={{minHeight: "30px"}}>
                          {"Tam denetim yap"}
                        </button>
                        {" "}
                      </div>
                      {" "}
                      </>
                    ) : null}
                    {" "}
                    {v.searching ? (
                      <>
                      {" "}
                      <div style={{display: "flex", alignItems: "center", gap: "10px", padding: "10px 16px 0", fontSize: "13px", color: "#44546B"}}>
                        <span>
                          {"“"}{v.q}{"” için "}
                          <b>
                            {v.resultCount}
                          </b>
                          {" sonuç, tüm kasada"}
                        </span>
                        <button className="lnk" onClick={v.clearQ}>
                          {"Aramayı temizle"}
                        </button>
                      </div>
                      {" "}
                      </>
                    ) : null}
                    {" "}
                    <div style={{flex: "1 1 0", minHeight: "0", overflow: "auto"}}>
                      {" "}
                      {v.listView ? (
                        <>
                        {" "}
                        {v.hasRows ? (
                          <>
                          {" "}
                          <div className="frow" style={{position: "sticky", top: "0", zIndex: "1", background: "#F7FAFE", borderBottom: "1px solid #D8E3F3"}}>
                            {" "}
                            <input type="checkbox" className="cb" checked={v.allSel} onChange={v.toggleAll} aria-label="Tümünü seç" />
                            {" "}
                            <div className="fname" style={{minHeight: "34px", fontSize: "12px", fontWeight: "600", color: "#5A6A80"}}>
                              <span>
                                {"Ad"}
                              </span>
                              <span>
                                {"Tür"}
                              </span>
                              <span style={{textAlign: "right"}}>
                                {"Boyut"}
                              </span>
                              <span>
                                {"Değiştirilme"}
                              </span>
                            </div>
                            {" "}
                          </div>
                          {" "}
                          </>
                        ) : null}
                        {" "}
                        {(v.rows || []).map((r: any, i0: number) => (
                          <Fragment key={i0}>
                            {" "}
                            <div className="frow an" onContextMenu={r.ctx} style={{background: r.bg, animationDelay: r.dl}}>
                              {" "}
                              <input type="checkbox" className="cb" checked={r.chk} onChange={r.toggle} aria-label={r.cbl} />
                              {" "}
                              <button className="fname" onClick={r.click} onDoubleClick={r.dbl} aria-pressed={r.on}>
                                {" "}
                                <span style={{display: "flex", alignItems: "center", gap: "10px", minWidth: "0"}}>
                                  {" "}
                                  <span style={{width: "30px", height: "30px", flex: "none", borderRadius: "7px", display: "flex", alignItems: "center", justifyContent: "center", background: r.icBg, color: r.icC}}>
                                    <svg className="ic ic16" viewBox="0 0 24 24" aria-hidden="true">
                                      <path d={r.ic} />
                                    </svg>
                                  </span>
                                  {" "}
                                  <span style={{minWidth: "0", display: "flex", flexDirection: "column"}}>
                                    <span style={{whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis", fontWeight: r.fw}}>
                                      {r.n}
                                    </span>
                                    {r.hasLoc ? (
                                      <>
                                      <span style={{fontSize: "11px", color: "#5A6A80"}}>
                                        {r.loc}
                                      </span>
                                      </>
                                    ) : null}
                                  </span>
                                  {" "}
                                </span>
                                {" "}
                                <span style={{color: "#44546B"}}>
                                  {r.typ}
                                </span>
                                <span style={{color: "#44546B", textAlign: "right"}}>
                                  {r.s}
                                </span>
                                <span style={{color: "#44546B"}}>
                                  {r.d}
                                </span>
                                {" "}
                              </button>
                              {" "}
                            </div>
                            {" "}
                          </Fragment>
                        ))}
                        {" "}
                        </>
                      ) : null}
                      {" "}
                      {v.gridView ? (
                        <>
                        {" "}
                        <div style={{display: "grid", gridTemplateColumns: "repeat(auto-fill, minmax(124px, 1fr))", gap: "12px", padding: "16px"}}>
                          {" "}
                          {(v.rows || []).map((r: any, i0: number) => (
                            <Fragment key={i0}>
                              {" "}
                              <div className="an" onContextMenu={r.ctx} style={{position: "relative", animationDelay: r.dl}}>
                                {" "}
                                <input type="checkbox" className="cb" checked={r.chk} onChange={r.toggle} aria-label={r.cbl} style={{position: "absolute", top: "8px", left: "-4px", zIndex: "1"}} />
                                {" "}
                                <button className="gcard" onClick={r.click} onDoubleClick={r.dbl} aria-pressed={r.on} style={{borderColor: r.gBd, background: r.bg}}>
                                  {" "}
                                  <span style={{width: "56px", height: "56px", borderRadius: "12px", display: "flex", alignItems: "center", justifyContent: "center", background: r.icBg, color: r.icC}}>
                                    <svg className="ic ic28" viewBox="0 0 24 24" aria-hidden="true">
                                      <path d={r.ic} />
                                    </svg>
                                  </span>
                                  {" "}
                                  <span style={{fontSize: "12px", fontWeight: "500", width: "100%", whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis"}}>
                                    {r.n}
                                  </span>
                                  {" "}
                                  <span style={{fontSize: "11px", color: "#5A6A80"}}>
                                    {r.s}
                                  </span>
                                  {" "}
                                </button>
                                {" "}
                              </div>
                              {" "}
                            </Fragment>
                          ))}
                          {" "}
                        </div>
                        {" "}
                        </>
                      ) : null}
                      {" "}
                      {v.noRows ? (
                        <>
                        {" "}
                        <div className="an" style={{display: "flex", flexDirection: "column", alignItems: "center", gap: "12px", padding: "56px 24px", textAlign: "center"}}>
                          {" "}
                          <span style={{position: "relative", width: "244px", height: "104px", display: "flex", alignItems: "center", justifyContent: "center"}}>
                            <svg width="244" height="104" viewBox="0 0 244 104" aria-hidden="true" style={{position: "absolute", inset: "0"}}>
                              <defs>
                                <radialGradient id="bosSolma" cx=".5" cy=".5" r=".6">
                                  <stop offset=".45" stopColor="#ffffff" stopOpacity="0" />
                                  <stop offset="1" stopColor="#ffffff" stopOpacity="1" />
                                </radialGradient>
                              </defs>
                              <rect x="0" y="0" width="20" height="20" rx="5" fill="#1D5BD8" fillOpacity=".55" />
                              <rect x="28" y="0" width="20" height="20" rx="5" fill="#1D5BD8" fillOpacity=".55" />
                              <rect x="56" y="0" width="20" height="20" rx="5" fill="#1D5BD8" fillOpacity=".55" />
                              <rect x="84" y="0" width="20" height="20" rx="5" fill="#E3EDFF" fillOpacity="1" />
                              <rect x="112" y="0" width="20" height="20" rx="5" fill="#E3EDFF" fillOpacity="1" />
                              <rect x="140" y="0" width="20" height="20" rx="5" fill="#1D5BD8" fillOpacity=".55" />
                              <rect x="168" y="0" width="20" height="20" rx="5" fill="#E3EDFF" fillOpacity="1" />
                              <rect x="196" y="0" width="20" height="20" rx="5" fill="#1D5BD8" fillOpacity=".55" />
                              <rect x="224" y="0" width="20" height="20" rx="5" fill="#E3EDFF" fillOpacity="1" />
                              <rect x="0" y="28" width="20" height="20" rx="5" fill="#E3EDFF" fillOpacity="1" />
                              <rect x="28" y="28" width="20" height="20" rx="5" fill="#E3EDFF" fillOpacity="1" />
                              <rect x="56" y="28" width="20" height="20" rx="5" fill="#E3EDFF" fillOpacity="1" />
                              <rect x="168" y="28" width="20" height="20" rx="5" fill="#E3EDFF" fillOpacity="1" />
                              <rect x="196" y="28" width="20" height="20" rx="5" fill="#E3EDFF" fillOpacity="1" />
                              <rect x="224" y="28" width="20" height="20" rx="5" fill="#E3EDFF" fillOpacity="1" />
                              <rect x="0" y="56" width="20" height="20" rx="5" fill="#E3EDFF" fillOpacity="1" />
                              <rect x="28" y="56" width="20" height="20" rx="5" fill="#E3EDFF" fillOpacity="1" />
                              <rect x="56" y="56" width="20" height="20" rx="5" fill="#E3EDFF" fillOpacity="1" />
                              <rect x="168" y="56" width="20" height="20" rx="5" fill="#1D5BD8" fillOpacity=".55" />
                              <rect x="196" y="56" width="20" height="20" rx="5" fill="#1D5BD8" fillOpacity=".55" />
                              <rect x="224" y="56" width="20" height="20" rx="5" fill="#E3EDFF" fillOpacity="1" />
                              <rect x="0" y="84" width="20" height="20" rx="5" fill="#E3EDFF" fillOpacity="1" />
                              <rect x="28" y="84" width="20" height="20" rx="5" fill="#E3EDFF" fillOpacity="1" />
                              <rect x="56" y="84" width="20" height="20" rx="5" fill="#E3EDFF" fillOpacity="1" />
                              <rect x="84" y="84" width="20" height="20" rx="5" fill="#E3EDFF" fillOpacity="1" />
                              <rect x="112" y="84" width="20" height="20" rx="5" fill="#1D5BD8" fillOpacity=".55" />
                              <rect x="140" y="84" width="20" height="20" rx="5" fill="#E3EDFF" fillOpacity="1" />
                              <rect x="168" y="84" width="20" height="20" rx="5" fill="#1D5BD8" fillOpacity=".55" />
                              <rect x="196" y="84" width="20" height="20" rx="5" fill="#E3EDFF" fillOpacity="1" />
                              <rect x="224" y="84" width="20" height="20" rx="5" fill="#E3EDFF" fillOpacity="1" />
                              <rect width="244" height="104" fill="url(#bosSolma)" />
                            </svg>
                            <span style={{position: "relative", width: "72px", height: "72px", borderRadius: "18px", background: "#1D5BD8", color: "#fff", display: "flex", alignItems: "center", justifyContent: "center", boxShadow: "0 12px 28px rgba(29,91,216,.28)"}}>
                              <svg className="ic ic40" viewBox="0 0 24 24" aria-hidden="true">
                                <path d={v.emptyIc} />
                              </svg>
                            </span>
                          </span>
                          {" "}
                          <div style={{fontSize: "16px", fontWeight: "600"}}>
                            {v.emptyTitle}
                          </div>
                          {" "}
                          <div style={{fontSize: "13px", color: "#5A6A80", maxWidth: "340px"}}>
                            {v.emptyText}
                          </div>
                          {" "}
                          {v.emptyCta ? (
                            <>
                            <button className="b bp bsm" onClick={v.addFiles}>
                              <svg className="ic ic16" viewBox="0 0 24 24" aria-hidden="true">
                                <path d={v.ic.upload} />
                              </svg>
                              {"Dosya ekle"}
                            </button>
                            </>
                          ) : null}
                          {" "}
                        </div>
                        {" "}
                        </>
                      ) : null}
                      {" "}
                    </div>
                    {" "}
                    <div style={{flex: "none", display: "flex", alignItems: "center", gap: "16px", padding: "0 16px", height: "34px", borderTop: "1px solid #D8E3F3", background: "#F7FAFE", fontSize: "12px", color: "#5A6A80"}}>
                      {" "}
                      <span>
                        {v.countText}
                      </span>
                      <span>
                        {v.selText}
                      </span>
                      {" "}
                      <span style={{marginLeft: "auto", display: "inline-flex", gap: "6px", alignItems: "center"}}>
                        <svg className="ic ic16" viewBox="0 0 24 24" aria-hidden="true">
                          <path d={v.ic.shield} />
                        </svg>
                        {"Tümü XChaCha20-Poly1305 ile şifreli"}
                      </span>
                      {" "}
                    </div>
                    {" "}
                    {v.hasQueue ? (
                      <>
                      {" "}
                      <div className="pop" style={{flex: "none", borderTop: "1px solid #BFD0EA", background: "#fff", boxShadow: "0 -6px 18px rgba(10,31,68,.06)"}}>
                        {" "}
                        <div style={{display: "flex", alignItems: "center", gap: "10px", padding: "10px 16px"}}>
                          {" "}
                          {v.qRunning ? (
                            <>
                            <span className="spin" style={{width: "14px", height: "14px", borderRadius: "50%", border: "2px solid #C7DAFD", borderTopColor: "#1D5BD8"}} />
                            </>
                          ) : null}
                          {" "}
                          {v.qIdle ? (
                            <>
                            <svg className="ic ic16" viewBox="0 0 24 24" aria-hidden="true" style={{color: "#1D5BD8"}}>
                              <path d={v.ic.check} />
                            </svg>
                            </>
                          ) : null}
                          {" "}
                          <span style={{fontSize: "13px", fontWeight: "600"}}>
                            {"İşlemler"}
                          </span>
                          <span style={{fontSize: "12px", color: "#5A6A80"}}>
                            {v.qSummary}
                          </span>
                          {" "}
                          <button className="lnk" onClick={v.toggleQ} style={{marginLeft: "auto"}}>
                            {v.qToggleL}
                          </button>
                          {" "}
                        </div>
                        {" "}
                        {v.qOpen ? (
                          <>
                          {" "}
                          <div style={{maxHeight: "150px", overflow: "auto", padding: "0 16px 10px", display: "flex", flexDirection: "column", gap: "8px"}}>
                            {" "}
                            {(v.queueRows || []).map((qq: any, i0: number) => (
                              <Fragment key={i0}>
                                {" "}
                                <div style={{display: "grid", gridTemplateColumns: "20px minmax(0, 1fr) 160px 40px", gap: "10px", alignItems: "center", fontSize: "12px"}}>
                                  {" "}
                                  <svg className="ic ic16" viewBox="0 0 24 24" aria-hidden="true" style={{color: qq.icC}}>
                                    <path d={qq.ic} />
                                  </svg>
                                  {" "}
                                  <span style={{minWidth: "0"}}>
                                    <span style={{display: "block", whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis", fontWeight: "500"}}>
                                      {qq.n}
                                    </span>
                                    <span style={{display: "block", color: qq.lc}}>
                                      {qq.lab}
                                    </span>
                                  </span>
                                  {" "}
                                  <span className="bar" style={{height: "6px"}}>
                                    <span className={qq.cls} style={{width: qq.w, transition: "width .15s linear"}} />
                                  </span>
                                  {" "}
                                  <span className="mono" style={{textAlign: "right", color: "#44546B"}}>
                                    {qq.p}
                                  </span>
                                  {" "}
                                </div>
                                {" "}
                              </Fragment>
                            ))}
                            {" "}
                          </div>
                          {" "}
                          </>
                        ) : null}
                        {" "}
                      </div>
                      {" "}
                      </>
                    ) : null}
                    {" "}
                    {v.drag ? (
                      <>
                      {" "}
                      <div className="fd" style={{position: "absolute", inset: "10px", borderRadius: "14px", border: "2px dashed #1D5BD8", background: "rgba(227, 237, 255, .92)", display: "flex", flexDirection: "column", alignItems: "center", justifyContent: "center", gap: "12px", pointerEvents: "none", zIndex: "5"}}>
                        {" "}
                        <span style={{width: "72px", height: "72px", borderRadius: "50%", background: "#1D5BD8", color: "#fff", display: "flex", alignItems: "center", justifyContent: "center", animation: "pop .3s both"}}>
                          <svg className="ic ic28" viewBox="0 0 24 24" aria-hidden="true">
                            <path d={v.ic.upload} />
                          </svg>
                        </span>
                        {" "}
                        <span style={{fontSize: "17px", fontWeight: "600", color: "#0A1F44"}}>
                          {"Bırak, şifreleyip kasaya ekleyelim"}
                        </span>
                        {" "}
                        <span style={{fontSize: "13px", color: "#33435A"}}>
                          {"Hedef: "}{v.folderTitle}
                        </span>
                        {" "}
                      </div>
                      {" "}
                      </>
                    ) : null}
                    {" "}
                  </div>
                  {" "}
                  <div style={{width: "290px", flex: "none", borderLeft: "1px solid #D8E3F3", background: "#F7FAFE", overflow: "auto"}}>
                    {" "}
                    {v.detNone ? (
                      <>
                      {" "}
                      <div className="anr" style={{padding: "20px", display: "flex", flexDirection: "column", gap: "16px"}}>
                        {" "}
                        <span style={{width: "56px", height: "56px", borderRadius: "14px", background: "#E3EDFF", color: "#1D5BD8", display: "flex", alignItems: "center", justifyContent: "center"}}>
                          <svg className="ic ic28" viewBox="0 0 24 24" aria-hidden="true">
                            <path d={v.ic.folder} />
                          </svg>
                        </span>
                        {" "}
                        <div>
                          <div style={{fontSize: "16px", fontWeight: "600"}}>
                            {v.folderTitle}
                          </div>
                          <div style={{fontSize: "13px", color: "#5A6A80"}}>
                            {v.folderInfo}
                          </div>
                        </div>
                        {" "}
                        <div style={{border: "1.5px dashed #9DB8E3", borderRadius: "12px", padding: "18px", display: "flex", flexDirection: "column", alignItems: "center", gap: "8px", textAlign: "center", background: "#fff"}}>
                          {" "}
                          <svg className="ic ic28" viewBox="0 0 24 24" aria-hidden="true" style={{color: "#1D5BD8"}}>
                            <path d={v.ic.upload} />
                          </svg>
                          {" "}
                          <span style={{fontSize: "13px", fontWeight: "600"}}>
                            {"Dosyaları buraya sürükle"}
                          </span>
                          {" "}
                          <span style={{fontSize: "12px", color: "#5A6A80"}}>
                            {"Bırakılan dosyalar şifrelenerek bu klasöre eklenir. Asılları yerinde kalır."}
                          </span>
                          {" "}
                        </div>
                        {" "}
                        <div style={{fontSize: "12px", color: "#5A6A80", lineHeight: "1.6"}}>
                          {"Çift tıkla: aç · Sağ tık: işlemler menüsü · Kutucuklar: çoklu seçim"}
                        </div>
                        {" "}
                      </div>
                      {" "}
                      </>
                    ) : null}
                    {" "}
                    {v.detFile ? (
                      <>
                      {" "}
                      <div className="anr" style={{padding: "18px", display: "flex", flexDirection: "column", gap: "14px"}}>
                        {" "}
                        <div style={{height: "140px", borderRadius: "12px", background: v.dPrevBg, border: "1px solid #D8E3F3", display: "flex", alignItems: "center", justifyContent: "center", overflow: "hidden", position: "relative"}}>
                          {" "}
                          {v.dIsImg ? (
                            <>
                            <svg width="100%" height="100%" viewBox="0 0 290 140" preserveAspectRatio="xMidYMid slice" aria-hidden="true">
                              <rect width="290" height="140" fill="#C7DAFD" />
                              <circle cx="214" cy="40" r="16" fill="#F3F7FD" />
                              <path d="M0 140l70-62 46 38 50-54 124 78z" fill="#7FA8F5" />
                              <path d="M0 140l96-44 70 44z" fill="#4F86EE" />
                            </svg>
                            </>
                          ) : null}
                          {" "}
                          {v.dIsDoc ? (
                            <>
                            <span style={{width: "84px", height: "108px", borderRadius: "6px", background: "#fff", boxShadow: "0 4px 14px rgba(10,31,68,.12)", padding: "14px 12px", boxSizing: "border-box", display: "flex", flexDirection: "column", gap: "7px"}}>
                              <span style={{height: "6px", width: "60%", background: "#1D5BD8", borderRadius: "3px"}} />
                              <span style={{height: "4px", background: "#D8E3F3", borderRadius: "2px"}} />
                              <span style={{height: "4px", background: "#D8E3F3", borderRadius: "2px"}} />
                              <span style={{height: "4px", width: "80%", background: "#D8E3F3", borderRadius: "2px"}} />
                              <span style={{height: "4px", background: "#D8E3F3", borderRadius: "2px"}} />
                              <span style={{height: "4px", width: "50%", background: "#D8E3F3", borderRadius: "2px"}} />
                            </span>
                            </>
                          ) : null}
                          {" "}
                          {v.dIsOther ? (
                            <>
                            <svg className="ic ic40" viewBox="0 0 24 24" aria-hidden="true" style={{color: "#1D5BD8"}}>
                              <path d={v.dIc} />
                            </svg>
                            </>
                          ) : null}
                          {" "}
                          <span style={{position: "absolute", left: "10px", bottom: "10px", display: "inline-flex", gap: "5px", alignItems: "center", height: "22px", padding: "0 8px", borderRadius: "11px", background: "#0A1F44", color: "#fff", fontSize: "11px", fontWeight: "500"}}>
                            <svg className="ic" viewBox="0 0 24 24" aria-hidden="true" style={{width: "12px", height: "12px"}}>
                              <path d={v.ic.lock} />
                            </svg>
                            {"Şifreli"}
                          </span>
                          {" "}
                        </div>
                        {" "}
                        <div>
                          <div style={{fontSize: "15px", fontWeight: "600", overflowWrap: "anywhere"}}>
                            {v.dName}
                          </div>
                          <div style={{fontSize: "12px", color: "#5A6A80"}}>
                            {v.dType}{" · "}{v.dSize}
                          </div>
                        </div>
                        {" "}
                        <div style={{display: "flex", gap: "8px"}}>
                          {" "}
                          <button className="b bp bsm" onClick={v.openSel} disabled={v.openOff} style={{flex: "1"}}>
                            <svg className="ic ic16" viewBox="0 0 24 24" aria-hidden="true">
                              <path d={v.ic.eye} />
                            </svg>
                            {"Aç"}
                          </button>
                          {" "}
                          <button className="b bs bsm" onClick={v.exportSel} style={{flex: "1"}}>
                            <svg className="ic ic16" viewBox="0 0 24 24" aria-hidden="true">
                              <path d={v.ic.download} />
                            </svg>
                            {"Dışa aktar"}
                          </button>
                          {" "}
                        </div>
                        {" "}
                        {v.dNoOpen ? (
                          <>
                          <div style={{fontSize: "12px", lineHeight: "1.5", color: "#44546B", padding: "10px 12px", borderRadius: "8px", background: "#EEF4FF"}}>
                            {v.dType}{" dosyaları uygulama içinde açılmaz. Dışa aktarıp kendi programında açabilirsin."}
                          </div>
                          </>
                        ) : null}
                        {" "}
                        <dl className="kv" style={{gridTemplateColumns: "104px minmax(0, 1fr)", fontSize: "12px", gap: "9px 12px"}}>
                          <dt>
                            {"Konum"}
                          </dt>
                          <dd>
                            {v.dLoc}
                          </dd>
                          <dt>
                            {"Değiştirilme"}
                          </dt>
                          <dd>
                            {v.dDate}
                          </dd>
                          <dt>
                            {"Kasadaki boyutu"}
                          </dt>
                          <dd>
                            {v.dEncSize}
                          </dd>
                          <dt>
                            {"Diskteki adı"}
                          </dt>
                          <dd className="mono" style={{fontSize: "11px"}}>
                            {v.dEnc}
                          </dd>
                          <dt>
                            {"Şifreleme"}
                          </dt>
                          <dd>
                            {"XChaCha20-Poly1305"}
                          </dd>
                          <dt>
                            {"Bütünlük"}
                          </dt>
                          <dd style={{display: "inline-flex", gap: "5px", alignItems: "center"}}>
                            <svg className="ic" viewBox="0 0 24 24" aria-hidden="true" style={{width: "14px", height: "14px", color: "#1D5BD8"}}>
                              <path d={v.ic.check} />
                            </svg>
                            {v.dInteg}
                          </dd>
                        </dl>
                        {" "}
                        <div style={{display: "flex", gap: "6px", borderTop: "1px solid #D8E3F3", paddingTop: "12px"}}>
                          {" "}
                          <button className="b bg bsm" onClick={v.renameSel} style={{flex: "1"}}>
                            <svg className="ic ic16" viewBox="0 0 24 24" aria-hidden="true">
                              <path d={v.ic.pencil} />
                            </svg>
                            {"Ad"}
                          </button>
                          {" "}
                          <button className="b bg bsm" onClick={v.moveSel} style={{flex: "1"}}>
                            <svg className="ic ic16" viewBox="0 0 24 24" aria-hidden="true">
                              <path d={v.ic.move} />
                            </svg>
                            {"Taşı"}
                          </button>
                          {" "}
                          <button className="b bg bsm" onClick={v.deleteSel} style={{flex: "1", color: "#A61B1B"}}>
                            <svg className="ic ic16" viewBox="0 0 24 24" aria-hidden="true">
                              <path d={v.ic.trash} />
                            </svg>
                            {"Sil"}
                          </button>
                          {" "}
                        </div>
                        {" "}
                      </div>
                      {" "}
                      </>
                    ) : null}
                    {" "}
                    {v.detDir ? (
                      <>
                      {" "}
                      <div className="anr" style={{padding: "20px", display: "flex", flexDirection: "column", gap: "14px"}}>
                        {" "}
                        <span style={{width: "56px", height: "56px", borderRadius: "14px", background: "#E3EDFF", color: "#1D5BD8", display: "flex", alignItems: "center", justifyContent: "center"}}>
                          <svg className="ic ic28" viewBox="0 0 24 24" aria-hidden="true">
                            <path d={v.ic.folder} />
                          </svg>
                        </span>
                        {" "}
                        <div>
                          <div style={{fontSize: "16px", fontWeight: "600"}}>
                            {v.dName}
                          </div>
                          <div style={{fontSize: "13px", color: "#5A6A80"}}>
                            {v.dDirInfo}
                          </div>
                        </div>
                        {" "}
                        <div style={{display: "flex", gap: "8px"}}>
                          <button className="b bp bsm" onClick={v.openSel} style={{flex: "1"}}>
                            {"Klasörü aç"}
                          </button>
                          <button className="b bs bsm" onClick={v.renameSel} style={{flex: "1"}}>
                            {"Yeniden adlandır"}
                          </button>
                        </div>
                        {" "}
                        <button className="b bs bsm" onClick={v.exportSel}>
                          <svg className="ic ic16" viewBox="0 0 24 24" aria-hidden="true">
                            <path d={v.ic.download} />
                          </svg>
                          {"Klasörü dışa aktar"}
                        </button>
                        {" "}
                      </div>
                      {" "}
                      </>
                    ) : null}
                    {" "}
                    {v.detMulti ? (
                      <>
                      {" "}
                      <div className="anr" style={{padding: "20px", display: "flex", flexDirection: "column", gap: "14px"}}>
                        {" "}
                        <span style={{width: "56px", height: "56px", borderRadius: "14px", background: "#1D5BD8", color: "#fff", display: "flex", alignItems: "center", justifyContent: "center", fontSize: "22px", fontWeight: "700"}}>
                          {v.selCount}
                        </span>
                        {" "}
                        <div>
                          <div style={{fontSize: "16px", fontWeight: "600"}}>
                            {v.selCount}{" öğe seçildi"}
                          </div>
                          <div style={{fontSize: "13px", color: "#5A6A80"}}>
                            {"Toplam "}{v.selSize}
                          </div>
                        </div>
                        {" "}
                        <button className="b bs bsm" onClick={v.exportSel}>
                          <svg className="ic ic16" viewBox="0 0 24 24" aria-hidden="true">
                            <path d={v.ic.download} />
                          </svg>
                          {"Seçilenleri dışa aktar"}
                        </button>
                        {" "}
                        <button className="b bs bsm" onClick={v.moveSel}>
                          <svg className="ic ic16" viewBox="0 0 24 24" aria-hidden="true">
                            <path d={v.ic.move} />
                          </svg>
                          {"Başka klasöre taşı"}
                        </button>
                        {" "}
                        <button className="b bs bsm" onClick={v.deleteSel} style={{color: "#A61B1B"}}>
                          <svg className="ic ic16" viewBox="0 0 24 24" aria-hidden="true">
                            <path d={v.ic.trash} />
                          </svg>
                          {"Seçilenleri sil"}
                        </button>
                        {" "}
                        <button className="lnk" onClick={v.clearSel} style={{alignSelf: "flex-start"}}>
                          {"Seçimi kaldır"}
                        </button>
                        {" "}
                      </div>
                      {" "}
                      </>
                    ) : null}
                    {" "}
                  </div>
                  {" "}
                </div>
                {" "}
                </>
              ) : null}
              {" "}
              {v.isEtkinlik ? (
                <>
                {" "}
                <div style={{padding: "22px 24px 28px", display: "flex", flexDirection: "column", gap: "16px"}}>
                  {" "}
                  <div style={{display: "grid", gridTemplateColumns: "repeat(4, minmax(0, 1fr))", gap: "16px"}}>
                    {" "}
                    {(v.logStats || []).map((ls: any, i0: number) => (
                      <Fragment key={i0}>
                        {" "}
                        <div className="card an" style={{padding: "14px 16px", display: "flex", alignItems: "center", gap: "12px", animationDelay: ls.dl}}>
                          <span style={{width: "36px", height: "36px", borderRadius: "9px", background: ls.bg, color: ls.fg, display: "flex", alignItems: "center", justifyContent: "center"}}>
                            <svg className="ic" viewBox="0 0 24 24" aria-hidden="true">
                              <path d={ls.ic} />
                            </svg>
                          </span>
                          <span>
                            <span style={{display: "block", fontSize: "20px", fontWeight: "700"}}>
                              {ls.v}
                            </span>
                            <span style={{display: "block", fontSize: "12px", color: "#5A6A80"}}>
                              {ls.l}
                            </span>
                          </span>
                        </div>
                        {" "}
                      </Fragment>
                    ))}
                    {" "}
                  </div>
                  {" "}
                  <div className="card an" style={{display: "flex", flexDirection: "column", animationDelay: "120ms"}}>
                    {" "}
                    <div style={{display: "flex", alignItems: "center", gap: "8px", flexWrap: "wrap", padding: "14px 16px", borderBottom: "1px solid #D8E3F3"}}>
                      {" "}
                      {(v.logFilts || []).map((lf: any, i0: number) => (
                        <Fragment key={i0}>
                          <button className="chip" onClick={lf.pick} aria-pressed={lf.on} style={{background: lf.bg, color: lf.c, borderColor: lf.bd}}>
                            {lf.l}
                            <span style={{fontSize: "11px", opacity: ".75"}}>
                              {lf.n}
                            </span>
                          </button>
                        </Fragment>
                      ))}
                      {" "}
                      <span style={{marginLeft: "auto", fontSize: "12px", color: "#5A6A80"}}>
                        {"Kayıt kasanın içinde şifreli tutulur, dışarı gönderilmez."}
                      </span>
                      {" "}
                    </div>
                    {" "}
                    <div style={{display: "grid", gridTemplateColumns: "120px 34px minmax(0, 220px) minmax(0, 1fr) 110px", gap: "12px", padding: "8px 16px", background: "#F7FAFE", borderBottom: "1px solid #D8E3F3", fontSize: "12px", fontWeight: "600", color: "#5A6A80"}}>
                      <span>
                        {"Zaman"}
                      </span>
                      <span />
                      <span>
                        {"Olay"}
                      </span>
                      <span>
                        {"Ayrıntı"}
                      </span>
                      <span>
                        {"Sistem"}
                      </span>
                    </div>
                    {" "}
                    {(v.logRows || []).map((lg: any, i0: number) => (
                      <Fragment key={i0}>
                        {" "}
                        <div className="an" style={{display: "grid", gridTemplateColumns: "120px 34px minmax(0, 220px) minmax(0, 1fr) 110px", gap: "12px", alignItems: "center", padding: "10px 16px", borderBottom: "1px solid #EDF2FA", fontSize: "13px", animationDelay: lg.dl, background: lg.rowBg}}>
                          {" "}
                          <span style={{color: "#44546B"}}>
                            {lg.t}
                          </span>
                          {" "}
                          <span style={{width: "28px", height: "28px", borderRadius: "7px", display: "flex", alignItems: "center", justifyContent: "center", background: lg.bg, color: lg.fg}}>
                            <svg className="ic ic16" viewBox="0 0 24 24" aria-hidden="true">
                              <path d={lg.ic} />
                            </svg>
                          </span>
                          {" "}
                          <span style={{fontWeight: "600"}}>
                            {lg.ev}
                          </span>
                          {" "}
                          <span style={{color: "#44546B", minWidth: "0", overflowWrap: "anywhere"}}>
                            {lg.det}
                          </span>
                          {" "}
                          <span style={{color: "#44546B"}}>
                            {lg.sys}
                          </span>
                          {" "}
                        </div>
                        {" "}
                      </Fragment>
                    ))}
                    {" "}
                  </div>
                  {" "}
                </div>
                {" "}
                </>
              ) : null}
              {" "}
              {v.isGuvenlik ? (
                <>
                {" "}
                <div style={{padding: "22px 24px 28px", display: "grid", gridTemplateColumns: "repeat(2, minmax(0, 1fr))", gap: "16px", alignItems: "start"}}>
                  {" "}
                  <div style={{display: "flex", flexDirection: "column", gap: "16px"}}>
                    {" "}
                    <div className="card an" style={{padding: "20px", display: "flex", flexDirection: "column", gap: "14px"}}>
                      {" "}
                      <div style={{display: "flex", gap: "12px", alignItems: "flex-start"}}>
                        <span style={{width: "40px", height: "40px", flex: "none", borderRadius: "10px", background: "#E3EDFF", color: "#1D5BD8", display: "flex", alignItems: "center", justifyContent: "center"}}>
                          <svg className="ic" viewBox="0 0 24 24" aria-hidden="true">
                            <path d={v.ic.key} />
                          </svg>
                        </span>
                        <div style={{flex: "1"}}>
                          <h2 className="ct">
                            {"Kasa şifresi"}
                          </h2>
                          <p className="cs">
                            {"Son değişiklik: "}{v.pwDate}{" · Güç: Güçlü"}
                          </p>
                        </div>
                        <button className="b bs bsm" onClick={v.dlgSifre}>
                          {"Değiştir"}
                        </button>
                      </div>
                      {" "}
                      <div style={{fontSize: "13px", color: "#44546B", lineHeight: "1.5"}}>
                        {"Şifreyi değiştirmek dosyaları yeniden şifrelemez; yalnızca ana anahtarın kilidi değişir, birkaç saniye sürer."}
                      </div>
                      {" "}
                    </div>
                    {" "}
                    <div className="card an" style={{padding: "20px", display: "flex", flexDirection: "column", gap: "14px", animationDelay: "40ms"}}>
                      {" "}
                      <div style={{display: "flex", gap: "12px", alignItems: "flex-start"}}>
                        <span style={{width: "40px", height: "40px", flex: "none", borderRadius: "10px", background: v.recIcBg, color: v.recIcC, display: "flex", alignItems: "center", justifyContent: "center"}}>
                          <svg className="ic" viewBox="0 0 24 24" aria-hidden="true">
                            <path d={v.ic.life} />
                          </svg>
                        </span>
                        <div style={{flex: "1"}}>
                          <h2 className="ct">
                            {"Kurtarma anahtarı"}
                          </h2>
                          <p className="cs">
                            {v.recStatus}
                          </p>
                        </div>
                      </div>
                      {" "}
                      {v.noRecKey ? (
                        <>
                        <div style={{display: "flex", gap: "10px", padding: "12px 14px", borderRadius: "10px", background: "#FDF3E3", border: "1px solid #F2D8AE", color: "#6B3A06", fontSize: "13px", lineHeight: "1.5"}}>
                          <svg className="ic" viewBox="0 0 24 24" aria-hidden="true">
                            <path d={v.ic.alert} />
                          </svg>
                          <span>
                            {"Kurtarma anahtarı yok. Şifreni unutursan dosyaların açılamaz."}
                          </span>
                        </div>
                        </>
                      ) : null}
                      {" "}
                      <div style={{display: "flex", gap: "8px"}}>
                        <button className="b bp bsm" onClick={v.dlgRecNew}>
                          {v.recNewL}
                        </button>
                        {v.recKey ? (
                          <>
                          <button className="b bs bsm" onClick={v.dlgRecDel}>
                            {"Kaldır"}
                          </button>
                          </>
                        ) : null}
                      </div>
                      {" "}
                    </div>
                    {" "}
                    <div className="card an" style={{padding: "20px", display: "flex", flexDirection: "column", gap: "14px", animationDelay: "80ms"}}>
                      {" "}
                      <div style={{display: "flex", gap: "12px", alignItems: "flex-start"}}>
                        <span style={{width: "40px", height: "40px", flex: "none", borderRadius: "10px", background: "#E3EDFF", color: "#1D5BD8", display: "flex", alignItems: "center", justifyContent: "center"}}>
                          <svg className="ic" viewBox="0 0 24 24" aria-hidden="true">
                            <path d={v.ic.cpuKey} />
                          </svg>
                        </span>
                        <div style={{flex: "1"}}>
                          <h2 className="ct">
                            {"Şifre koruma düzeyi"}
                          </h2>
                          <p className="cs">
                            {"Argon2id ile şifreni tahmin etmeyi yavaşlatır. Yüksek düzey, açılışı biraz uzatır."}
                          </p>
                        </div>
                      </div>
                      {" "}
                      <div role="radiogroup" aria-label="Şifre koruma düzeyi" style={{display: "flex", flexDirection: "column", gap: "8px"}}>
                        {" "}
                        {(v.kdfs || []).map((kd: any, i0: number) => (
                          <Fragment key={i0}>
                            {" "}
                            <label style={{display: "flex", alignItems: "center", gap: "12px", padding: "12px 14px", borderRadius: "10px", border: `1.5px solid ${kd.bd}`, background: kd.bg, cursor: "pointer", transition: "border-color .15s"}}>
                              {" "}
                              <input type="radio" name="kdf" checked={kd.on} onChange={kd.pick} style={{accentColor: "#1D5BD8", width: "16px", height: "16px", margin: "0"}} />
                              {" "}
                              <span style={{flex: "1"}}>
                                <span style={{display: "block", fontSize: "14px", fontWeight: "600"}}>
                                  {kd.l}
                                </span>
                                <span style={{display: "block", fontSize: "12px", color: "#5A6A80"}}>
                                  {kd.m}{" bellek · açılış "}{kd.t}
                                </span>
                              </span>
                              {" "}
                              {kd.rec ? (
                                <>
                                <span style={{fontSize: "11px", fontWeight: "600", color: "#1749B0", background: "#E3EDFF", padding: "3px 8px", borderRadius: "10px"}}>
                                  {"Önerilen"}
                                </span>
                                </>
                              ) : null}
                              {" "}
                            </label>
                            {" "}
                          </Fragment>
                        ))}
                        {" "}
                      </div>
                      {" "}
                    </div>
                    {" "}
                  </div>
                  {" "}
                  <div style={{display: "flex", flexDirection: "column", gap: "16px"}}>
                    {" "}
                    <div className="card an" style={{padding: "20px", display: "flex", flexDirection: "column", gap: "14px", animationDelay: "60ms"}}>
                      {" "}
                      <div style={{display: "flex", gap: "12px", alignItems: "flex-start"}}>
                        <span style={{width: "40px", height: "40px", flex: "none", borderRadius: "10px", background: "#E3EDFF", color: "#1D5BD8", display: "flex", alignItems: "center", justifyContent: "center"}}>
                          <svg className="ic" viewBox="0 0 24 24" aria-hidden="true">
                            <path d={v.ic.clock} />
                          </svg>
                        </span>
                        <div style={{flex: "1"}}>
                          <h2 className="ct">
                            {"Otomatik kilit"}
                          </h2>
                          <p className="cs">
                            {"İşlem yapılmazsa kasa kilitlenir ve anahtarlar bellekten silinir."}
                          </p>
                        </div>
                      </div>
                      {" "}
                      <div className="seg" role="radiogroup" aria-label="Otomatik kilit süresi" style={{alignSelf: "flex-start"}}>
                        {(v.autos || []).map((au: any, i0: number) => (
                          <Fragment key={i0}>
                            <button role="radio" aria-checked={au.on} onClick={au.pick} style={{background: au.bg, color: au.c}}>
                              {au.l}
                            </button>
                          </Fragment>
                        ))}
                      </div>
                      {" "}
                      {(v.lockToggles || []).map((lt: any, i0: number) => (
                        <Fragment key={i0}>
                          {" "}
                          <div style={{display: "flex", alignItems: "center", gap: "14px", paddingTop: "12px", borderTop: "1px solid #EDF2FA"}}>
                            {" "}
                            <span style={{flex: "1"}}>
                              <span style={{display: "block", fontSize: "14px", fontWeight: "500"}}>
                                {lt.l}
                              </span>
                              <span style={{display: "block", fontSize: "12px", color: "#5A6A80"}}>
                                {lt.d}
                              </span>
                            </span>
                            {" "}
                            <button className={`tg ${lt.cls}`} role="switch" aria-checked={lt.on} aria-label={lt.l} onClick={lt.click}>
                              <span />
                            </button>
                            {" "}
                          </div>
                          {" "}
                        </Fragment>
                      ))}
                      {" "}
                    </div>
                    {" "}
                    <div className="card an" style={{padding: "20px", display: "flex", flexDirection: "column", gap: "14px", animationDelay: "100ms"}}>
                      {" "}
                      <div style={{display: "flex", gap: "12px", alignItems: "flex-start"}}>
                        <span style={{width: "40px", height: "40px", flex: "none", borderRadius: "10px", background: "#E3EDFF", color: "#1D5BD8", display: "flex", alignItems: "center", justifyContent: "center"}}>
                          <svg className="ic" viewBox="0 0 24 24" aria-hidden="true">
                            <path d={v.ic.shield} />
                          </svg>
                        </span>
                        <div style={{flex: "1"}}>
                          <h2 className="ct">
                            {"Yanlış şifre koruması"}
                          </h2>
                          <p className="cs">
                            {"5 yanlış denemeden sonra bekleme başlar, her seferinde iki katına çıkar."}
                          </p>
                        </div>
                      </div>
                      {" "}
                      <div style={{display: "flex", alignItems: "center", gap: "6px"}}>
                        {(v.lvSteps || []).map((lv: any, i0: number) => (
                          <Fragment key={i0}>
                            <span style={{flex: "1", textAlign: "center", padding: "10px 0", borderRadius: "8px", background: lv.bg, color: lv.c, fontSize: "13px", fontWeight: "600"}}>
                              {lv.t}
                            </span>
                          </Fragment>
                        ))}
                      </div>
                      {" "}
                      <div style={{fontSize: "12px", color: "#5A6A80", lineHeight: "1.5"}}>
                        {"Bekleme yalnızca uygulamayı kullananları yavaşlatır; USB'yi kopyalayan biri bunu atlayabilir. Bu yüzden asıl koruma şifrenin gücüdür."}
                      </div>
                      {" "}
                    </div>
                    {" "}
                    <div className="card an" style={{padding: "20px", display: "flex", flexDirection: "column", gap: "12px", animationDelay: "140ms"}}>
                      {" "}
                      <div style={{display: "flex", gap: "12px", alignItems: "flex-start"}}>
                        <span style={{width: "40px", height: "40px", flex: "none", borderRadius: "10px", background: "#E3EDFF", color: "#1D5BD8", display: "flex", alignItems: "center", justifyContent: "center"}}>
                          <svg className="ic" viewBox="0 0 24 24" aria-hidden="true">
                            <path d={v.ic.refresh} />
                          </svg>
                        </span>
                        <div style={{flex: "1"}}>
                          <h2 className="ct">
                            {"Ana anahtarı yenile"}
                          </h2>
                          <p className="cs">
                            {"Şifren veya USB'nin bir kopyası ele geçtiyse, tüm dosyaları yeni bir anahtarla yeniden şifreler."}
                          </p>
                        </div>
                        <button className="b bs bsm" onClick={v.dlgRekey}>
                          {"Yenile"}
                        </button>
                      </div>
                      {" "}
                    </div>
                    {" "}
                    <div className="card an" style={{padding: "20px", display: "flex", flexDirection: "column", gap: "10px", animationDelay: "180ms", background: "#F7FAFF"}}>
                      {" "}
                      <h2 className="ct">
                        {"Emanet neyi korumaz"}
                      </h2>
                      {" "}
                      <ul style={{margin: "0", paddingLeft: "18px", fontSize: "13px", lineHeight: "1.7", color: "#44546B"}}>
                        <li>
                          {"Bilgisayarda tuş kaydedici varsa şifren görülebilir."}
                        </li>
                        <li>
                          {"Dışa aktardığın dosyalar şifresiz kopyadır."}
                        </li>
                        <li>
                          {"Kasa açıkken bilgisayara erişen biri dosyaları görebilir."}
                        </li>
                      </ul>
                      {" "}
                    </div>
                    {" "}
                  </div>
                  {" "}
                </div>
                {" "}
                </>
              ) : null}
              {" "}
              {v.isBakim ? (
                <>
                {" "}
                <div style={{padding: "22px 24px 28px", display: "grid", gridTemplateColumns: "repeat(2, minmax(0, 1fr))", gap: "16px", alignItems: "start"}}>
                  {" "}
                  <div style={{display: "flex", flexDirection: "column", gap: "16px"}}>
                    {" "}
                    <div className="card an" style={{padding: "20px", display: "flex", flexDirection: "column", gap: "14px"}}>
                      {" "}
                      <div style={{display: "flex", gap: "12px", alignItems: "flex-start"}}>
                        <span style={{width: "40px", height: "40px", flex: "none", borderRadius: "10px", background: "#E3EDFF", color: "#1D5BD8", display: "flex", alignItems: "center", justifyContent: "center"}}>
                          <svg className="ic" viewBox="0 0 24 24" aria-hidden="true">
                            <path d={v.ic.scan} />
                          </svg>
                        </span>
                        <div style={{flex: "1"}}>
                          <h2 className="ct">
                            {"Bütünlük denetimi"}
                          </h2>
                          <p className="cs">
                            {"Son denetim: "}{v.lastScan}
                          </p>
                        </div>
                      </div>
                      {" "}
                      <div style={{fontSize: "13px", color: "#44546B", lineHeight: "1.5"}}>
                        {"Hızlı denetim başlıkları okur. Tam denetim her dosyanın şifreli içeriğini doğrular; değişmiş ya da bozulmuş dosyayı bulur."}
                      </div>
                      {" "}
                      {v.scanIdle ? (
                        <>
                        <div style={{display: "flex", gap: "8px"}}>
                          <button className="b bs bsm" onClick={v.scanQuick}>
                            {"Hızlı denetim"}
                          </button>
                          <button className="b bp bsm" onClick={v.scanFull}>
                            {"Tam denetim"}
                          </button>
                        </div>
                        </>
                      ) : null}
                      {" "}
                      {v.scanning ? (
                        <>
                        {" "}
                        <div className="pop" style={{display: "flex", flexDirection: "column", gap: "8px"}}>
                          {" "}
                          <div style={{display: "flex", justifyContent: "space-between", fontSize: "13px"}}>
                            <span style={{fontWeight: "600"}}>
                              {v.scanLabel}
                            </span>
                            <span className="mono">
                              {v.scanTotal}{" dosya"}
                            </span>
                          </div>
                          {" "}
                          <div className="bar" style={{height: "10px"}}>
                            <span className="stripe" style={{width: v.scanW, transition: "width .1s linear"}} />
                          </div>
                          {" "}
                          <span className="mono" style={{fontSize: "12px", color: "#5A6A80", whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis"}}>
                            {v.scanCur}
                          </span>
                          {" "}
                        </div>
                        {" "}
                        </>
                      ) : null}
                      {" "}
                      {v.hasScanRes ? (
                        <>
                        {" "}
                        <div className="pop" style={{display: "flex", gap: "12px", padding: "12px 14px", borderRadius: "10px", background: "#EEF4FF", border: "1px solid #C7DAFD", fontSize: "13px", color: "#1E3560", lineHeight: "1.5"}}>
                          <svg className="ic" viewBox="0 0 24 24" aria-hidden="true" style={{color: "#1D5BD8"}}>
                            <path d={v.ic.check} />
                          </svg>
                          <span>
                            {v.scanResText}
                          </span>
                        </div>
                        {" "}
                        </>
                      ) : null}
                      {" "}
                    </div>
                    {" "}
                    <div className="card an" style={{padding: "20px", display: "flex", flexDirection: "column", gap: "14px", animationDelay: "40ms"}}>
                      {" "}
                      <div style={{display: "flex", gap: "12px", alignItems: "flex-start"}}>
                        <span style={{width: "40px", height: "40px", flex: "none", borderRadius: "10px", background: "#E3EDFF", color: "#1D5BD8", display: "flex", alignItems: "center", justifyContent: "center"}}>
                          <svg className="ic" viewBox="0 0 24 24" aria-hidden="true">
                            <path d={v.ic.tool} />
                          </svg>
                        </span>
                        <div style={{flex: "1"}}>
                          <h2 className="ct">
                            {"Onarım"}
                          </h2>
                          <p className="cs">
                            {"Yarım kalan ya da bozulan işlemleri toparlar."}
                          </p>
                        </div>
                      </div>
                      {" "}
                      {v.partial ? (
                        <>
                        {" "}
                        <div style={{display: "flex", alignItems: "center", gap: "12px", padding: "12px 14px", borderRadius: "10px", border: "1px solid #D8E3F3", background: "#F7FAFE"}}>
                          {" "}
                          <svg className="ic" viewBox="0 0 24 24" aria-hidden="true" style={{color: "#1D5BD8"}}>
                            <path d={v.ic.file} />
                          </svg>
                          {" "}
                          <span style={{flex: "1", minWidth: "0"}}>
                            <span style={{display: "block", fontSize: "13px", fontWeight: "600"}}>
                              {v.partialTitle}
                            </span>
                            <span style={{display: "block", fontSize: "12px", color: "#5A6A80"}}>
                              {v.partialText}
                            </span>
                          </span>
                          {" "}
                          <button className="b bp bsm" onClick={v.bannerAdd} style={{minHeight: "30px"}}>
                            {"Tam denetim yap"}
                          </button>
                          {" "}
                        </div>
                        {" "}
                        </>
                      ) : null}
                      {" "}
                      {v.noPartial ? (
                        <>
                        <div style={{fontSize: "13px", color: "#44546B"}}>
                          {"Yarım kalan işlem yok."}
                        </div>
                        </>
                      ) : null}
                      {" "}
                    </div>
                    {" "}
                    <div className="card an" style={{padding: "20px", display: "flex", flexDirection: "column", gap: "12px", animationDelay: "80ms"}}>
                      {" "}
                      <div style={{display: "flex", alignItems: "center", gap: "14px"}}>
                        {" "}
                        <span style={{width: "40px", height: "40px", flex: "none", borderRadius: "10px", background: "#E3EDFF", color: "#1D5BD8", display: "flex", alignItems: "center", justifyContent: "center"}}>
                          <svg className="ic" viewBox="0 0 24 24" aria-hidden="true">
                            <path d={v.ic.eyeOff} />
                          </svg>
                        </span>
                        {" "}
                        <span style={{flex: "1"}}>
                          <span style={{display: "block", fontSize: "15px", fontWeight: "600"}}>
                            {"Dosya boyutlarını gizle"}
                          </span>
                          <span style={{display: "block", fontSize: "12px", color: "#5A6A80"}}>
                            {"Şifreli dosyaları 64 KB'lık bloklara yuvarlar. Kasa biraz büyür."}
                          </span>
                        </span>
                        {" "}
                        <button className={`tg ${v.sizeHideCls}`} role="switch" aria-checked={v.sizeHideS} aria-label="Dosya boyutlarını gizle" onClick={v.togSizeHide}>
                          <span />
                        </button>
                        {" "}
                      </div>
                      {" "}
                    </div>
                    {" "}
                  </div>
                  {" "}
                  <div style={{display: "flex", flexDirection: "column", gap: "16px"}}>
                    {" "}
                    <div className="card an" style={{display: "flex", flexDirection: "column", animationDelay: "60ms"}}>
                      {" "}
                      <div style={{padding: "20px 20px 10px", display: "flex", gap: "12px", alignItems: "flex-start"}}>
                        <span style={{width: "40px", height: "40px", flex: "none", borderRadius: "10px", background: "#E3EDFF", color: "#1D5BD8", display: "flex", alignItems: "center", justifyContent: "center"}}>
                          <svg className="ic" viewBox="0 0 24 24" aria-hidden="true">
                            <path d={v.ic.cpu} />
                          </svg>
                        </span>
                        <div>
                          <h2 className="ct">
                            {"USB'deki programlar"}
                          </h2>
                          <p className="cs">
                            {"Aynı kasa iki sistemde de açılır."}
                          </p>
                        </div>
                      </div>
                      {" "}
                      {(v.progs || []).map((pg: any, i0: number) => (
                        <Fragment key={i0}>
                          {" "}
                          <div style={{display: "flex", alignItems: "center", gap: "12px", padding: "12px 20px", borderTop: "1px solid #EDF2FA"}}>
                            {" "}
                            <span style={{flex: "1", minWidth: "0"}}>
                              <span style={{display: "block", fontSize: "14px", fontWeight: "600"}}>
                                {pg.n}
                              </span>
                              <span className="mono" style={{display: "block", fontSize: "12px", color: "#5A6A80"}}>
                                {pg.d}
                              </span>
                            </span>
                            {" "}
                            {pg.ok ? (
                              <>
                              <span style={{display: "inline-flex", gap: "5px", alignItems: "center", fontSize: "12px", fontWeight: "600", color: "#1749B0", background: "#E3EDFF", padding: "4px 10px", borderRadius: "12px"}}>
                                <svg className="ic" viewBox="0 0 24 24" aria-hidden="true" style={{width: "13px", height: "13px"}}>
                                  <path d={v.ic.check} />
                                </svg>
                                {pg.durum}
                              </span>
                              </>
                            ) : null}
                            {" "}
                            {pg.missing ? (
                              <>
                              <button className="b bp bsm" onClick={pg.add} style={{minHeight: "30px"}}>
                                {"USB'ye ekle"}
                              </button>
                              </>
                            ) : null}
                            {" "}
                          </div>
                          {" "}
                        </Fragment>
                      ))}
                      {" "}
                    </div>
                    {" "}
                    <div className="card an" style={{padding: "20px", display: "flex", flexDirection: "column", gap: "14px", animationDelay: "100ms"}}>
                      {" "}
                      <h2 className="ct">
                        {"Kasa bilgileri"}
                      </h2>
                      {" "}
                      <dl className="kv">
                        <dt>
                          {"Konum"}
                        </dt>
                        <dd className="mono" style={{fontSize: "12px", overflowWrap: "anywhere"}}>
                          {v.kasaKonum}
                        </dd>
                        <dt>
                          {"Dosya sistemi"}
                        </dt>
                        <dd>
                          {v.usbFs}
                        </dd>
                        <dt>
                          {"Kasa biçimi"}
                        </dt>
                        <dd>
                          {"Sürüm 1"}
                        </dd>
                        <dt>
                          {"Algoritma sürümü"}
                        </dt>
                        <dd>
                          {"1 · XChaCha20-Poly1305 + Argon2id"}
                        </dd>
                        <dt>
                          {"Şifre koruması"}
                        </dt>
                        <dd>
                          {"Argon2id · "}{v.kdfMem}
                        </dd>
                        <dt>
                          {"Şifreli dosya"}
                        </dt>
                        <dd>
                          {v.totalFilesText}{" · "}{v.kasaSize}
                        </dd>
                        <dt>
                          {"Kasa kimliği"}
                        </dt>
                        <dd className="mono" style={{fontSize: "12px"}}>
                          {v.kasaKimlik}
                        </dd>
                      </dl>
                      {" "}
                    </div>
                    {" "}
                    <div className="card an" style={{padding: "20px", display: "flex", alignItems: "center", gap: "14px", animationDelay: "140ms"}}>
                      {" "}
                      <span style={{width: "40px", height: "40px", flex: "none", borderRadius: "10px", background: "#E3EDFF", color: "#1D5BD8", display: "flex", alignItems: "center", justifyContent: "center"}}>
                        <svg className="ic" viewBox="0 0 24 24" aria-hidden="true">
                          <path d={v.ic.usb} />
                        </svg>
                      </span>
                      {" "}
                      <span style={{flex: "1"}}>
                        <span style={{display: "block", fontSize: "15px", fontWeight: "600"}}>
                          {"USB sağlık testi"}
                        </span>
                        <span style={{display: "block", fontSize: "12px", color: "#5A6A80"}}>
                          {"Belleğe test verisi yazıp geri okur, sahte kapasiteyi ve bozuk alanı yakalar. Komut satırı programıyla çalışır."}
                        </span>
                      </span>
                      {" "}
                      <button className="b bs bsm" onClick={v.usbTest}>
                        {"Nasıl çalıştırılır"}
                      </button>
                      {" "}
                    </div>
                    {" "}
                  </div>
                  {" "}
                </div>
                {" "}
                </>
              ) : null}
              {" "}
              {v.isAyar ? (
                <>
                {" "}
                <div style={{padding: "22px 24px 28px", display: "flex", flexDirection: "column", gap: "16px", maxWidth: "820px"}}>
                  {" "}
                  <div className="card an">
                    {" "}
                    <div style={{padding: "18px 20px 6px"}}>
                      <h2 className="ct">
                        {"Genel"}
                      </h2>
                    </div>
                    {" "}
                    {(v.genToggles || []).map((gt: any, i0: number) => (
                      <Fragment key={i0}>
                        {" "}
                        <div className="srow">
                          <span style={{flex: "1"}}>
                            <span style={{display: "block", fontSize: "14px", fontWeight: "500"}}>
                              {gt.l}
                            </span>
                            <span style={{display: "block", fontSize: "12px", color: "#5A6A80"}}>
                              {gt.d}
                            </span>
                          </span>
                          <button className={`tg ${gt.cls}`} role="switch" aria-checked={gt.on} aria-label={gt.l} onClick={gt.click}>
                            <span />
                          </button>
                        </div>
                        {" "}
                      </Fragment>
                    ))}
                    {" "}
                  </div>
                  {" "}
                  <div className="card an" style={{animationDelay: "60ms"}}>
                    {" "}
                    <div style={{padding: "18px 20px 6px"}}>
                      <h2 className="ct">
                        {"Dosyalar"}
                      </h2>
                    </div>
                    {" "}
                    <div className="srow">
                      <span style={{flex: "1"}}>
                        <span style={{display: "block", fontSize: "14px", fontWeight: "500"}}>
                          {"Varsayılan görünüm"}
                        </span>
                        <span style={{display: "block", fontSize: "12px", color: "#5A6A80"}}>
                          {"Dosyalar bölümü açıldığında"}
                        </span>
                      </span>
                      <div className="seg" role="radiogroup" aria-label="Varsayılan görünüm">
                        <button role="radio" aria-checked={v.vListS} onClick={v.vList} style={{background: v.vListBg, color: v.vListC}}>
                          {"Liste"}
                        </button>
                        <button role="radio" aria-checked={v.vGridS} onClick={v.vGrid} style={{background: v.vGridBg, color: v.vGridC}}>
                          {"Izgara"}
                        </button>
                      </div>
                    </div>
                    {" "}
                    <div className="srow">
                      <span style={{flex: "1", minWidth: "0"}}>
                        <span style={{display: "block", fontSize: "14px", fontWeight: "500"}}>
                          {"Dışa aktarma klasörü"}
                        </span>
                        <span className="mono" style={{display: "block", fontSize: "12px", color: "#5A6A80"}}>
                          {v.exportDir}
                        </span>
                      </span>
                      <button className="b bs bsm" onClick={v.pickExport}>
                        {"Değiştir"}
                      </button>
                    </div>
                    {" "}
                    {(v.fileToggles || []).map((ft: any, i0: number) => (
                      <Fragment key={i0}>
                        {" "}
                        <div className="srow">
                          <span style={{flex: "1"}}>
                            <span style={{display: "block", fontSize: "14px", fontWeight: "500"}}>
                              {ft.l}
                            </span>
                            <span style={{display: "block", fontSize: "12px", color: "#5A6A80"}}>
                              {ft.d}
                            </span>
                          </span>
                          <button className={`tg ${ft.cls}`} role="switch" aria-checked={ft.on} aria-label={ft.l} onClick={ft.click}>
                            <span />
                          </button>
                        </div>
                        {" "}
                      </Fragment>
                    ))}
                    {" "}
                    <div className="srow">
                      <span style={{flex: "1"}}>
                        <span style={{display: "block", fontSize: "14px", fontWeight: "500"}}>
                          {"Uygulama içinde açılan türler"}
                        </span>
                        <span style={{display: "block", fontSize: "12px", color: "#5A6A80"}}>
                          {"Bunlar diske yazılmadan, yalnızca bellekte açılır."}
                        </span>
                      </span>
                      <span style={{display: "flex", gap: "6px"}}>
                        <span className="pill" style={{fontSize: "12px", fontWeight: "600", color: "#1749B0", background: "#E3EDFF", padding: "4px 10px", borderRadius: "12px"}}>
                          {"PDF"}
                        </span>
                        <span style={{fontSize: "12px", fontWeight: "600", color: "#1749B0", background: "#E3EDFF", padding: "4px 10px", borderRadius: "12px"}}>
                          {"Metin"}
                        </span>
                        <span style={{fontSize: "12px", fontWeight: "600", color: "#1749B0", background: "#E3EDFF", padding: "4px 10px", borderRadius: "12px"}}>
                          {"Resim"}
                        </span>
                      </span>
                    </div>
                    {" "}
                  </div>
                  {" "}
                  <div className="card an" style={{animationDelay: "120ms", padding: "20px", display: "flex", gap: "18px", alignItems: "flex-start"}}>
                    {" "}
                    <svg width="56" height="56" viewBox="0 0 28 28" aria-hidden="true" style={{flex: "none"}}>
                      <rect width="28" height="28" rx="7" fill="#1D5BD8" />
                      <circle cx="14" cy="12" r="3.6" fill="#fff" />
                      <path d="M12.4 14.5h3.2l1 6h-5.2z" fill="#fff" />
                    </svg>
                    {" "}
                    <div style={{flex: "1", display: "flex", flexDirection: "column", gap: "10px"}}>
                      {" "}
                      <div>
                        <h2 className="ct">
                          {"Emanet "}{v.version}
                        </h2>
                        <p className="cs">
                          {v.versionNote}
                        </p>
                      </div>
                      {" "}
                      <dl className="kv" style={{gridTemplateColumns: "140px minmax(0, 1fr)"}}>
                        <dt>
                          {"Lisans"}
                        </dt>
                        <dd>
                          {"AGPL-3.0 · katkılar CLA ile"}
                        </dd>
                        <dt>
                          {"Ad ve logo"}
                        </dt>
                        <dd>
                          {"Emanet adı ve logosu lisansın dışındadır"}
                        </dd>
                        <dt>
                          {"Açık kaynak bileşenler"}
                        </dt>
                        <dd className="mono" style={{fontSize: "12px"}}>
                          {"chacha20poly1305 · argon2 · tauri"}
                        </dd>
                        <dt>
                          {"Güncelleme"}
                        </dt>
                        <dd>
                          {"Otomatik denetim yok; Emanet internete hiç çıkmaz"}
                        </dd>
                      </dl>
                      {" "}
                    </div>
                    {" "}
                  </div>
                  {" "}
                </div>
                {" "}
                </>
              ) : null}
              {" "}
            </div>
            {" "}
          </main>
          {" "}
          </>
        ) : null}
        {" "}
        {v.hasMenu ? (
          <>
          {" "}
          <div role="menu" aria-label="Dosya işlemleri" className="pop" style={{position: "absolute", left: v.menuX, top: v.menuY, zIndex: "30", width: "220px", padding: "6px", boxSizing: "border-box", background: "#fff", border: "1px solid #BFD0EA", borderRadius: "10px", boxShadow: "0 14px 34px rgba(10,31,68,.18)"}}>
            {" "}
            <div style={{padding: "6px 12px 8px", fontSize: "12px", color: "#5A6A80", borderBottom: "1px solid #EDF2FA", marginBottom: "4px", whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis"}}>
              {v.menuTitle}
            </div>
            {" "}
            <button role="menuitem" className="mi" onClick={v.openSel} disabled={v.openOff} style={{opacity: v.menuOpenOp}}>
              <svg className="ic ic16" viewBox="0 0 24 24" aria-hidden="true">
                <path d={v.ic.eye} />
              </svg>
              {"Aç"}
            </button>
            {" "}
            <button role="menuitem" className="mi" onClick={v.exportSel}>
              <svg className="ic ic16" viewBox="0 0 24 24" aria-hidden="true">
                <path d={v.ic.download} />
              </svg>
              {"Dışa aktar…"}
            </button>
            {" "}
            <button role="menuitem" className="mi" onClick={v.moveSel}>
              <svg className="ic ic16" viewBox="0 0 24 24" aria-hidden="true">
                <path d={v.ic.move} />
              </svg>
              {"Taşı…"}
            </button>
            {" "}
            <button role="menuitem" className="mi" onClick={v.renameSel} disabled={v.notOne} style={{opacity: v.menuOneOp}}>
              <svg className="ic ic16" viewBox="0 0 24 24" aria-hidden="true">
                <path d={v.ic.pencil} />
              </svg>
              {"Yeniden adlandır"}
            </button>
            {" "}
            <div style={{height: "1px", background: "#EDF2FA", margin: "4px 0"}} />
            {" "}
            <button role="menuitem" className="mi mid" onClick={v.deleteSel} style={{color: "#A61B1B"}}>
              <svg className="ic ic16" viewBox="0 0 24 24" aria-hidden="true">
                <path d={v.ic.trash} />
              </svg>
              {"Sil…"}
            </button>
            {" "}
          </div>
          {" "}
          </>
        ) : null}
        {" "}
        {v.hasDlg ? (
          <>
          {" "}
          <div className="fd" style={{position: "absolute", inset: "0", zIndex: "40", background: "rgba(7, 23, 51, .5)", display: "flex", alignItems: "center", justifyContent: "center", padding: "24px"}}>
            {" "}
            <div role="dialog" aria-modal="true" aria-labelledby="dt" className="pop" style={{width: v.dlgW, maxWidth: "100%", maxHeight: "100%", overflow: "auto", background: "#fff", borderRadius: "14px", boxShadow: "0 28px 70px rgba(7,23,51,.35)", display: "flex", flexDirection: "column"}}>
              {" "}
              {v.dViewer ? (
                <>
                {" "}
                <div style={{display: "flex", alignItems: "center", gap: "12px", padding: "12px 16px", borderBottom: "1px solid #D8E3F3"}}>
                  {" "}
                  <span style={{width: "32px", height: "32px", borderRadius: "8px", background: "#E3EDFF", color: "#1D5BD8", display: "flex", alignItems: "center", justifyContent: "center"}}>
                    <svg className="ic ic16" viewBox="0 0 24 24" aria-hidden="true">
                      <path d={v.dIc} />
                    </svg>
                  </span>
                  {" "}
                  <div style={{flex: "1", minWidth: "0"}}>
                    <h2 id="dt" style={{margin: "0", fontSize: "15px", fontWeight: "600", whiteSpace: "nowrap", overflow: "hidden", textOverflow: "ellipsis"}}>
                      {v.dName}
                    </h2>
                    <div style={{fontSize: "12px", color: "#5A6A80", display: "inline-flex", gap: "5px", alignItems: "center"}}>
                      <svg className="ic" viewBox="0 0 24 24" aria-hidden="true" style={{width: "12px", height: "12px"}}>
                        <path d={v.ic.lock} />
                      </svg>
                      {"Yalnızca bellekte açık · diske yazılmadı"}
                    </div>
                  </div>
                  {" "}
                  {v.vIsPdf ? (
                    <>
                    <span style={{display: "inline-flex", alignItems: "center", gap: "4px", fontSize: "12px", color: "#44546B"}}>
                      <button className="ib" onClick={v.pgPrev} aria-label="Önceki sayfa" style={{width: "30px", height: "30px"}}>
                        <svg className="ic ic16" viewBox="0 0 24 24" aria-hidden="true">
                          <path d="M15 6l-6 6 6 6" />
                        </svg>
                      </button>
                      <span className="mono">
                        {v.vPage}{" / "}{v.vPages}
                      </span>
                      <button className="ib" onClick={v.pgNext} aria-label="Sonraki sayfa" style={{width: "30px", height: "30px"}}>
                        <svg className="ic ic16" viewBox="0 0 24 24" aria-hidden="true">
                          <path d={v.ic.chev} />
                        </svg>
                      </button>
                    </span>
                    </>
                  ) : null}
                  {" "}
                  <button className="ib" onClick={v.zoomOut} aria-label="Uzaklaştır" style={{width: "30px", height: "30px"}}>
                    <svg className="ic ic16" viewBox="0 0 24 24" aria-hidden="true">
                      <path d="M6 12h12" />
                    </svg>
                  </button>
                  <span className="mono" style={{fontSize: "12px", width: "40px", textAlign: "center"}}>
                    {v.zoomText}
                  </span>
                  <button className="ib" onClick={v.zoomIn} aria-label="Yakınlaştır" style={{width: "30px", height: "30px"}}>
                    <svg className="ic ic16" viewBox="0 0 24 24" aria-hidden="true">
                      <path d={v.ic.plus} />
                    </svg>
                  </button>
                  {" "}
                  <button className="ib" onClick={v.closeDlg} aria-label="Kapat" style={{width: "30px", height: "30px"}}>
                    <svg className="ic ic16" viewBox="0 0 24 24" aria-hidden="true">
                      <path d={v.ic.x} />
                    </svg>
                  </button>
                  {" "}
                </div>
                {" "}
                <div style={{background: "#E9F0FA", padding: "24px", height: "440px", boxSizing: "border-box", overflow: "auto", display: "flex", justifyContent: "center", alignItems: "flex-start"}}>
                  {" "}
                  {v.vIsText ? (
                    <>
                    <pre className="mono" style={{margin: "0", width: "100%", maxWidth: "620px", boxSizing: "border-box", background: "#fff", borderRadius: "8px", padding: "22px 24px", fontSize: v.vFont, lineHeight: "1.7", color: "#0B1B33", whiteSpace: "pre-wrap", boxShadow: "0 2px 10px rgba(10,31,68,.08)"}}>
                      {v.vText}
                    </pre>
                    </>
                  ) : null}
                  {" "}
                  {v.vIsPdf ? (
                    <>
                    <div style={{display: "flex", flexDirection: "column", alignItems: "center", gap: "10px"}}>
                      <canvas ref={v.pdfRef} aria-label={`${v.dName}, sayfa ${v.vPage}`} style={{background: "#fff", borderRadius: "4px", boxShadow: "0 4px 18px rgba(10,31,68,.14)"}} />
                      {v.vBusy ? (
                        <>
                        <span style={{fontSize: "12px", color: "#5A6A80"}}>
                          {"Sayfa çiziliyor…"}
                        </span>
                        </>
                      ) : null}
                    </div>
                    </>
                  ) : null}
                  {" "}
                  {v.vIsImg ? (
                    <>
                    <img src={v.vImgSrc} alt={v.dName} style={{width: v.vImgW, maxWidth: "none", height: "auto", borderRadius: "8px", boxShadow: "0 4px 18px rgba(10,31,68,.14)", transition: "width .2s"}} />
                    </>
                  ) : null}
                  {" "}
                </div>
                {" "}
                <div style={{display: "flex", alignItems: "center", gap: "10px", padding: "12px 16px", borderTop: "1px solid #D8E3F3", fontSize: "12px", color: "#5A6A80"}}>
                  <span>
                    {"Pencereyi kapatınca bellekteki kopya silinir."}
                  </span>
                  <button className="b bs bsm" onClick={v.exportFromViewer} style={{marginLeft: "auto"}}>
                    <svg className="ic ic16" viewBox="0 0 24 24" aria-hidden="true">
                      <path d={v.ic.download} />
                    </svg>
                    {"Dışa aktar"}
                  </button>
                </div>
                {" "}
                </>
              ) : null}
              {" "}
              {v.dAktar ? (
                <>
                {" "}
                <div style={{padding: "24px", display: "flex", flexDirection: "column", gap: "16px"}}>
                  {" "}
                  <h2 id="dt" style={{margin: "0", fontSize: "18px", fontWeight: "600"}}>
                    {"Şifresiz kopya olarak dışa aktar"}
                  </h2>
                  {" "}
                  <p style={{margin: "0", fontSize: "14px", color: "#44546B"}}>
                    {v.exportWhat}{" bu bilgisayara şifresiz olarak kaydedilecek."}
                  </p>
                  {" "}
                  <div style={{display: "flex", gap: "12px", padding: "12px 14px", borderRadius: "10px", background: "#FDF3E3", border: "1px solid #F2D8AE", color: "#6B3A06", fontSize: "13px", lineHeight: "1.5"}}>
                    <svg className="ic" viewBox="0 0 24 24" aria-hidden="true">
                      <path d={v.ic.alert} />
                    </svg>
                    <span>
                      {"Dışa aktarılan kopya kasanın koruması dışındadır. İşin bitince silmeyi unutma."}
                    </span>
                  </div>
                  {" "}
                  <div>
                    <span className="lbl">
                      {"Hedef klasör"}
                    </span>
                    <div style={{display: "flex", gap: "8px"}}>
                      <span className="in mono" style={{display: "flex", alignItems: "center", fontSize: "12px", background: "#F3F7FD", overflow: "hidden", whiteSpace: "nowrap", textOverflow: "ellipsis"}}>
                        {v.exportDir}
                      </span>
                      <button className="b bs bsm" onClick={v.pickExport}>
                        {"Değiştir"}
                      </button>
                    </div>
                  </div>
                  {" "}
                  {v.hasDlgErr ? (
                    <>
                    <span role="alert" style={{fontSize: "13px", color: "#A61B1B"}}>
                      {v.dlgErr}
                    </span>
                    </>
                  ) : null}
                  {" "}
                  <div style={{display: "flex", justifyContent: "flex-end", gap: "10px"}}>
                    <button className="b bs" onClick={v.closeDlg}>
                      {"Vazgeç"}
                    </button>
                    <button className="b bp" onClick={v.exportOk}>
                      {"Dışa aktar"}
                    </button>
                  </div>
                  {" "}
                </div>
                {" "}
                </>
              ) : null}
              {" "}
              {v.dSil ? (
                <>
                {" "}
                <div style={{padding: "24px", display: "flex", flexDirection: "column", gap: "16px"}}>
                  {" "}
                  <span style={{width: "44px", height: "44px", borderRadius: "50%", background: "#FDECEC", color: "#B42318", display: "flex", alignItems: "center", justifyContent: "center"}}>
                    <svg className="ic" viewBox="0 0 24 24" aria-hidden="true">
                      <path d={v.ic.trash} />
                    </svg>
                  </span>
                  {" "}
                  <h2 id="dt" style={{margin: "0", fontSize: "18px", fontWeight: "600"}}>
                    {v.delTitle}
                  </h2>
                  {" "}
                  <p style={{margin: "0", fontSize: "14px", lineHeight: "1.55", color: "#44546B"}}>
                    {"Emanet'te çöp kutusu yoktur. Silinen dosyanın şifreli kopyası USB'den kaldırılır ve geri getirilemez."}
                  </p>
                  {" "}
                  {v.hasDlgErr ? (
                    <>
                    <span role="alert" style={{fontSize: "13px", color: "#A61B1B"}}>
                      {v.dlgErr}
                    </span>
                    </>
                  ) : null}
                  {" "}
                  <div style={{display: "flex", justifyContent: "flex-end", gap: "10px"}}>
                    <button className="b bs" onClick={v.closeDlg}>
                      {"Vazgeç"}
                    </button>
                    <button className="b bd" onClick={v.deleteOk}>
                      {"Kalıcı olarak sil"}
                    </button>
                  </div>
                  {" "}
                </div>
                {" "}
                </>
              ) : null}
              {" "}
              {v.dAdlandir ? (
                <>
                {" "}
                <div style={{padding: "24px", display: "flex", flexDirection: "column", gap: "16px"}}>
                  {" "}
                  <h2 id="dt" style={{margin: "0", fontSize: "18px", fontWeight: "600"}}>
                    {"Yeniden adlandır"}
                  </h2>
                  {" "}
                  <div>
                    <label className="lbl" htmlFor="rn">
                      {"Yeni ad"}
                    </label>
                    <input id="rn" className="in" value={v.renameIn} onChange={v.onRename} />
                  </div>
                  {" "}
                  <div style={{fontSize: "12px", color: "#5A6A80"}}>
                    {"Ad kasanın içinde şifreli tutulur; USB'deki .mkc dosyasının adı değişmez."}
                  </div>
                  {" "}
                  {v.hasDlgErr ? (
                    <>
                    <span role="alert" style={{fontSize: "13px", color: "#A61B1B"}}>
                      {v.dlgErr}
                    </span>
                    </>
                  ) : null}
                  {" "}
                  <div style={{display: "flex", justifyContent: "flex-end", gap: "10px"}}>
                    <button className="b bs" onClick={v.closeDlg}>
                      {"Vazgeç"}
                    </button>
                    <button className="b bp" onClick={v.renameOk} disabled={v.renameOff}>
                      {"Kaydet"}
                    </button>
                  </div>
                  {" "}
                </div>
                {" "}
                </>
              ) : null}
              {" "}
              {v.dYeniKlasor ? (
                <>
                {" "}
                <div style={{padding: "24px", display: "flex", flexDirection: "column", gap: "16px"}}>
                  {" "}
                  <h2 id="dt" style={{margin: "0", fontSize: "18px", fontWeight: "600"}}>
                    {"Yeni klasör"}
                  </h2>
                  {" "}
                  <div>
                    <label className="lbl" htmlFor="nd">
                      {"Klasör adı"}
                    </label>
                    <input id="nd" className="in" value={v.newDirIn} onChange={v.onNewDir} placeholder="Örneğin: Faturalar" />
                  </div>
                  {" "}
                  <div style={{fontSize: "12px", color: "#5A6A80"}}>
                    {"Konum: "}{v.folderTitle}
                  </div>
                  {" "}
                  {v.hasDlgErr ? (
                    <>
                    <span role="alert" style={{fontSize: "13px", color: "#A61B1B"}}>
                      {v.dlgErr}
                    </span>
                    </>
                  ) : null}
                  {" "}
                  <div style={{display: "flex", justifyContent: "flex-end", gap: "10px"}}>
                    <button className="b bs" onClick={v.closeDlg}>
                      {"Vazgeç"}
                    </button>
                    <button className="b bp" onClick={v.newDirOk} disabled={v.newDirOff}>
                      {"Oluştur"}
                    </button>
                  </div>
                  {" "}
                </div>
                {" "}
                </>
              ) : null}
              {" "}
              {v.dTasi ? (
                <>
                {" "}
                <div style={{padding: "24px", display: "flex", flexDirection: "column", gap: "14px"}}>
                  {" "}
                  <h2 id="dt" style={{margin: "0", fontSize: "18px", fontWeight: "600"}}>
                    {v.moveTitle}
                  </h2>
                  {" "}
                  <div role="radiogroup" aria-label="Hedef klasör" style={{maxHeight: "280px", overflow: "auto", border: "1px solid #D8E3F3", borderRadius: "10px", padding: "6px"}}>
                    {" "}
                    {(v.moveTargets || []).map((mt: any, i0: number) => (
                      <Fragment key={i0}>
                        {" "}
                        <label style={{display: "flex", alignItems: "center", gap: "10px", minHeight: "36px", paddingLeft: mt.pad, paddingRight: "10px", borderRadius: "7px", background: mt.bg, cursor: "pointer", fontSize: "13px"}}>
                          {" "}
                          <input type="radio" name="mv" checked={mt.on} onChange={mt.pick} style={{accentColor: "#1D5BD8", margin: "0"}} />
                          {" "}
                          <svg className="ic ic16" viewBox="0 0 24 24" aria-hidden="true" style={{color: "#1D5BD8"}}>
                            <path d={v.ic.folder} />
                          </svg>
                          {mt.n}
                        </label>
                        {" "}
                      </Fragment>
                    ))}
                    {" "}
                  </div>
                  {" "}
                  {v.hasDlgErr ? (
                    <>
                    <span role="alert" style={{fontSize: "13px", color: "#A61B1B"}}>
                      {v.dlgErr}
                    </span>
                    </>
                  ) : null}
                  {" "}
                  <div style={{display: "flex", justifyContent: "flex-end", gap: "10px"}}>
                    <button className="b bs" onClick={v.closeDlg}>
                      {"Vazgeç"}
                    </button>
                    <button className="b bp" onClick={v.moveOk}>
                      {"Buraya taşı"}
                    </button>
                  </div>
                  {" "}
                </div>
                {" "}
                </>
              ) : null}
              {" "}
              {v.dSifre ? (
                <>
                {" "}
                <div style={{padding: "24px", display: "flex", flexDirection: "column", gap: "14px"}}>
                  {" "}
                  <h2 id="dt" style={{margin: "0", fontSize: "18px", fontWeight: "600"}}>
                    {"Şifreyi değiştir"}
                  </h2>
                  {" "}
                  <div>
                    <label className="lbl" htmlFor="s0">
                      {"Şu anki şifre"}
                    </label>
                    <input id="s0" className="in" type="password" value={v.s0} onChange={v.onS0} autoComplete="current-password" />
                  </div>
                  {" "}
                  <div>
                    <label className="lbl" htmlFor="s1">
                      {"Yeni şifre"}
                    </label>
                    <input id="s1" className="in" type="password" value={v.s1} onChange={v.onS1} autoComplete="new-password" />
                  </div>
                  {" "}
                  {v.hasS1 ? (
                    <>
                    <div style={{display: "flex", flexDirection: "column", gap: "6px"}}>
                      <div style={{display: "flex", gap: "4px"}}>
                        {(v.s1Segs || []).map((m: any, i0: number) => (
                          <Fragment key={i0}>
                            <span style={{flex: "1", height: "6px", borderRadius: "3px", background: m.bg, transition: "background-color .25s"}} />
                          </Fragment>
                        ))}
                      </div>
                      <span style={{fontSize: "13px", fontWeight: "600", color: v.s1C}}>
                        {v.s1L}
                      </span>
                    </div>
                    </>
                  ) : null}
                  {" "}
                  <div>
                    <label className="lbl" htmlFor="s2">
                      {"Yeni şifre (tekrar)"}
                    </label>
                    <input id="s2" className="in" type="password" value={v.s2} onChange={v.onS2} autoComplete="new-password" />
                  </div>
                  {" "}
                  {v.sMismatch ? (
                    <>
                    <span style={{fontSize: "13px", color: "#A61B1B"}}>
                      {"İki şifre aynı değil."}
                    </span>
                    </>
                  ) : null}
                  {" "}
                  <div style={{fontSize: "12px", color: "#5A6A80"}}>
                    {"Kurtarma anahtarın değişmez ve geçerli kalır."}
                  </div>
                  {" "}
                  {v.hasDlgErr ? (
                    <>
                    <span role="alert" style={{fontSize: "13px", color: "#A61B1B"}}>
                      {v.dlgErr}
                    </span>
                    </>
                  ) : null}
                  {" "}
                  <div style={{display: "flex", justifyContent: "flex-end", gap: "10px"}}>
                    <button className="b bs" onClick={v.closeDlg}>
                      {"Vazgeç"}
                    </button>
                    <button className="b bp" onClick={v.sifreOk} disabled={v.sifreOff}>
                      {"Şifreyi değiştir"}
                    </button>
                  </div>
                  {" "}
                </div>
                {" "}
                </>
              ) : null}
              {" "}
              {v.dRekey ? (
                <>
                {" "}
                <div style={{padding: "24px", display: "flex", flexDirection: "column", gap: "16px"}}>
                  {" "}
                  <h2 id="dt" style={{margin: "0", fontSize: "18px", fontWeight: "600"}}>
                    {"Ana anahtarı yenile"}
                  </h2>
                  {" "}
                  {v.rekeyIdle ? (
                    <>
                    {" "}
                    <p style={{margin: "0", fontSize: "14px", lineHeight: "1.55", color: "#44546B"}}>
                      {v.totalFilesText}{" yeni bir anahtarla baştan şifrelenecek. Bu sırada USB'yi çıkarma; işlem yarıda kalırsa Emanet bir sonraki açılışta kaldığı yerden sürdürür."}
                    </p>
                    {" "}
                    <div>
                      <label className="lbl" htmlFor="rp">
                        {"Şifren"}
                      </label>
                      <input id="rp" className="in" type="password" value={v.rkPw} onChange={v.onRkPw} autoComplete="current-password" />
                    </div>
                    {" "}
                    {v.hasDlgErr ? (
                      <>
                      <span role="alert" style={{fontSize: "13px", color: "#A61B1B"}}>
                        {v.dlgErr}
                      </span>
                      </>
                    ) : null}
                    {" "}
                    <div style={{display: "flex", justifyContent: "flex-end", gap: "10px"}}>
                      <button className="b bs" onClick={v.closeDlg}>
                        {"Vazgeç"}
                      </button>
                      <button className="b bp" onClick={v.rekeyStart} disabled={v.rekeyOff}>
                        {"Yenilemeyi başlat"}
                      </button>
                    </div>
                    {" "}
                    </>
                  ) : null}
                  {" "}
                  {v.rekeyRun ? (
                    <>
                    {" "}
                    <div style={{display: "flex", justifyContent: "space-between", fontSize: "13px"}}>
                      <span>
                        {"Yeniden şifreleniyor…"}
                      </span>
                      <span className="mono">
                        {v.rekeyTotal}{" dosya"}
                      </span>
                    </div>
                    {" "}
                    <div className="bar" style={{height: "10px"}}>
                      <span className="stripe" style={{width: v.rekeyW, transition: "width .12s linear"}} />
                    </div>
                    {" "}
                    <span style={{fontSize: "12px", color: "#5A6A80"}}>
                      {"USB'yi çıkarma."}
                    </span>
                    {" "}
                    </>
                  ) : null}
                  {" "}
                  {v.rekeyFin ? (
                    <>
                    {" "}
                    <div className="pop" style={{display: "flex", gap: "12px", padding: "12px 14px", borderRadius: "10px", background: "#EEF4FF", border: "1px solid #C7DAFD", fontSize: "13px", color: "#1E3560"}}>
                      <svg className="ic" viewBox="0 0 24 24" aria-hidden="true" style={{color: "#1D5BD8"}}>
                        <path d={v.ic.check} />
                      </svg>
                      <span>
                        {"Ana anahtar yenilendi. "}{v.totalFilesText}{" yeni anahtarla şifrelendi, eski anahtar silindi."}
                      </span>
                    </div>
                    {" "}
                    <div style={{display: "flex", justifyContent: "flex-end"}}>
                      <button className="b bp" onClick={v.closeDlg}>
                        {"Tamam"}
                      </button>
                    </div>
                    {" "}
                    </>
                  ) : null}
                  {" "}
                </div>
                {" "}
                </>
              ) : null}
              {" "}
              {v.dSeviye ? (
                <>
                {" "}
                <div style={{padding: "24px", display: "flex", flexDirection: "column", gap: "14px"}}>
                  {" "}
                  <h2 id="dt" style={{margin: "0", fontSize: "18px", fontWeight: "600"}}>
                    {"Şifre koruma düzeyi: "}{v.seviyeAd}
                  </h2>
                  {" "}
                  <p style={{margin: "0", fontSize: "14px", lineHeight: "1.55", color: "#44546B"}}>
                    {v.seviyeMetin}
                  </p>
                  {" "}
                  <div>
                    <label className="lbl" htmlFor="sp">
                      {"Şifren"}
                    </label>
                    <input id="sp" className="in" type="password" value={v.svPw} onChange={v.onSvPw} autoComplete="current-password" />
                  </div>
                  {" "}
                  {v.hasDlgErr ? (
                    <>
                    <span role="alert" style={{fontSize: "13px", color: "#A61B1B"}}>
                      {v.dlgErr}
                    </span>
                    </>
                  ) : null}
                  {" "}
                  <div style={{display: "flex", justifyContent: "flex-end", gap: "10px"}}>
                    <button className="b bs" onClick={v.closeDlg}>
                      {"Vazgeç"}
                    </button>
                    <button className="b bp" onClick={v.seviyeOk} disabled={v.seviyeOff}>
                      {v.seviyeBtn}
                    </button>
                  </div>
                  {" "}
                </div>
                {" "}
                </>
              ) : null}
              {" "}
              {v.dRecYeni ? (
                <>
                {" "}
                <div style={{padding: "24px", display: "flex", flexDirection: "column", gap: "14px"}}>
                  {" "}
                  <h2 id="dt" style={{margin: "0", fontSize: "18px", fontWeight: "600"}}>
                    {"Yeni kurtarma anahtarı"}
                  </h2>
                  {" "}
                  {v.recNewIdle ? (
                    <>
                    <p style={{margin: "0", fontSize: "14px", lineHeight: "1.55", color: "#44546B"}}>
                      {"Yeni bir kurtarma anahtarı oluşturulunca eskisi hemen geçersiz olur. Yenisini yazıp doğrulayana kadar bu pencereyi kapatma."}
                    </p>
                    {" "}
                    {v.hasDlgErr ? (
                      <>
                      <span role="alert" style={{fontSize: "13px", color: "#A61B1B"}}>
                        {v.dlgErr}
                      </span>
                      </>
                    ) : null}
                    {" "}
                    <div style={{display: "flex", justifyContent: "flex-end", gap: "10px"}}>
                      <button className="b bs" onClick={v.closeDlg}>
                        {"Vazgeç"}
                      </button>
                      <button className="b bp" onClick={v.recNewStart}>
                        {"Anahtarı oluştur"}
                      </button>
                    </div>
                    </>
                  ) : null}
                  {" "}
                  {v.recNewReady ? (
                    <>
                    <p style={{margin: "0", fontSize: "14px", color: "#44546B"}}>
                      {"Eski anahtar artık çalışmıyor. Bunu yaz ve USB'den ayrı sakla."}
                    </p>
                    {" "}
                    <div className="mono" style={{display: "grid", gridTemplateColumns: "repeat(7, minmax(0, 1fr))", gap: "8px", fontSize: "14px", padding: "14px", borderRadius: "10px", background: "#F7FAFF", border: "1px solid #BFD0EA"}}>
                      {" "}
                      {(v.newKeyGroups || []).map((kg: any, i0: number) => (
                        <Fragment key={i0}>
                          <span style={{textAlign: "center", padding: "6px 0", borderRadius: "6px", background: kg.bg, color: kg.c, letterSpacing: "0.05em"}}>
                            {kg.g}
                          </span>
                        </Fragment>
                      ))}
                      {" "}
                    </div>
                    {" "}
                    <div style={{display: "flex", gap: "8px"}}>
                      <button className="b bs bsm" onClick={v.copyKey}>
                        <svg className="ic ic16" viewBox="0 0 24 24" aria-hidden="true">
                          <path d={v.ic.copy} />
                        </svg>
                        {"Kopyala"}
                      </button>
                      <button className="b bs bsm" onClick={v.printKey}>
                        <svg className="ic ic16" viewBox="0 0 24 24" aria-hidden="true">
                          <path d={v.ic.print} />
                        </svg>
                        {"Yazdır"}
                      </button>
                      <button className="b bs bsm" onClick={v.saveKey}>
                        <svg className="ic ic16" viewBox="0 0 24 24" aria-hidden="true">
                          <path d={v.ic.download} />
                        </svg>
                        {"Dosyaya kaydet"}
                      </button>
                    </div>
                    {" "}
                    <div>
                      <label className="lbl" htmlFor="nk">
                        {"Doğrulamak için 6. grubu gir"}
                      </label>
                      <input id="nk" className="in mono" value={v.newKeyIn} onChange={v.onNewKey} maxLength={4} style={{maxWidth: "160px", letterSpacing: "0.1em", textTransform: "uppercase"}} />
                    </div>
                    {" "}
                    <div style={{display: "flex", justifyContent: "flex-end", gap: "10px"}}>
                      <button className="b bp" onClick={v.recNewOk} disabled={v.recNewOff}>
                        {"Anahtarı kaydet"}
                      </button>
                    </div>
                    {" "}
                    </>
                  ) : null}
                </div>
                {" "}
                </>
              ) : null}
              {" "}
              {v.dRecKaldir ? (
                <>
                {" "}
                <div style={{padding: "24px", display: "flex", flexDirection: "column", gap: "16px"}}>
                  {" "}
                  <h2 id="dt" style={{margin: "0", fontSize: "18px", fontWeight: "600"}}>
                    {"Kurtarma anahtarı kaldırılsın mı?"}
                  </h2>
                  {" "}
                  <p style={{margin: "0", fontSize: "14px", lineHeight: "1.55", color: "#44546B"}}>
                    {"Kaldırırsan şifreni unuttuğunda dosyalarını açmanın hiçbir yolu kalmaz."}
                  </p>
                  {" "}
                  <div style={{display: "flex", justifyContent: "flex-end", gap: "10px"}}>
                    <button className="b bs" onClick={v.closeDlg}>
                      {"Vazgeç"}
                    </button>
                    <button className="b bd" onClick={v.recDelOk}>
                      {"Anahtarı kaldır"}
                    </button>
                  </div>
                  {" "}
                </div>
                {" "}
                </>
              ) : null}
              {" "}
            </div>
            {" "}
          </div>
          {" "}
          </>
        ) : null}
        {" "}
        {v.hasToast ? (
          <>
          {" "}
          <div role="status" className="pop" style={{position: "absolute", left: "50%", bottom: "22px", transform: "translateX(-50%)", zIndex: "50", display: "flex", alignItems: "center", gap: "10px", maxWidth: "520px", padding: "12px 16px", borderRadius: "10px", background: "#0A1F44", color: "#fff", fontSize: "13px", boxShadow: "0 12px 30px rgba(7,23,51,.3)"}}>
            {" "}
            <svg className="ic ic16" viewBox="0 0 24 24" aria-hidden="true" style={{color: "#7FA8F5"}}>
              <path d={v.ic.check} />
            </svg>
            <span>
              {v.toast}
            </span>
            {" "}
          </div>
          {" "}
          </>
        ) : null}
        {" "}
      </div>
      {" "}
    </div>
  );
}
