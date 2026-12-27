(() => {
  const reports = JSON.parse(document.getElementById('reports').textContent);
  const el = (tag,cls,text) => {
    const node = document.createElement(tag);
    node.className = cls;
    if (text != null) node.textContent = text;
    return node;
  };
  const button = (label, action, cls='nav-item') => {
    const b = el('button',cls,label);
    b.type = 'button';
    b.onclick = action;
    return b;
  };
  const ms = n => (n / 1e6).toFixed(2);
  const labels = ['Joint note','Separate note','One topic','Two sources','Shared source',
    'Four topics','Missing tag','Second claim','Disagreement','Other tags'];
  const left = document.querySelector('.sidebar-left');
  const right = document.querySelector('.sidebar-right');
  const messages = document.getElementById('messages');
  const footer = document.getElementById('prompt-form');
  const status = document.getElementById('capture-status');
  const top = el('section','metrics');
  messages.before(top);
  let index=5, set=0;

  function go(i, dataset=set) {
    set=dataset;
    const {rows,scores,kind,rounds} = reports[set];
    index=Math.max(0,Math.min(rows.length-1,i));
    const row = rows[index], a=row.normal, b=row.shared;
    const live = kind==='live';
    const brand=el('div','brand','Pneumeral');
    left.replaceChildren(brand,el('div','nav-label','SYNTHETIC CHAT'));
    reports.forEach((report,i) => {
      left.append(button(report.kind==='live'?'API replay · '+report.passed+'/10':report.rounds+' local run'+(report.rounds===1?'':'s'),
        ()=>go(index,i),'nav-item tab'+(set===i?' selected':'')));
    });
    left.append(el('div','nav-label','TURN INDEX'));
    rows.forEach((r,i) => {
      const item=button('',()=>go(i),'nav-item turn'+(index===i?' selected':''));
      item.append(el('span','n',String(i+1).padStart(2,'0')),el('span','',labels[i]));
      item.setAttribute('aria-current',index===i?'step':'false');
      left.append(item);
    });
    document.getElementById('current-model-title').textContent='One check per source';
    status.className='capture-badge '+(row.correct?'done':'');
    status.textContent=row.correct?'Both correct':row.equalAnswers?'Same miss':'Answers differ';
    const metrics=el('div','grid');
    for (const [k,label] of [['checks','Retrieval checks'],['readNs','Retrieval · ms'],['totalNs','Whole chat · ms']]) {
      const group=el('div','metric');
      const format=arm=> k==='checks'?String(scores[arm].all[k].median):ms(scores[arm].all[k].median);
      group.append(el('div','small',label),el('div','figure',format('normal')+' → '+format('shared')));
      metrics.append(group);
    }
    top.replaceChildren(el('div','small', 'Normal → shared   /   10 turns   /   '+(live?'one live exchange per reader':'median of '+rounds+' local runs')),metrics);
    messages.replaceChildren();
    for (let i=0;i<=index;i++) {
      const r=rows[i],t=r.shared;
      const group=el('section','pair'+(i===index?' current':''));
      const note=el('button','marker','Turn '+(i+1)+'  ·  '+labels[i]);
      note.onclick=()=>go(i);
      group.append(note,el('div','message user',t.question),el('div','message assistant',t.answer));
      if (!r.equalAnswers) group.append(el('div','small','Normal reader returned '+r.normal.answer));
      messages.append(group);
    }
    messages.scrollTop=messages.scrollHeight;
    const prev=button('← Previous',()=>go(index-1),'prev');
    const next=button(index===9?'Restart':'Next turn →',()=>go((index+1)%10),'next');
    prev.disabled=index===0;
    footer.replaceChildren(prev,el('span','small','Replay  '+(index+1)+' / 10'),next);
    footer.onsubmit=e=>e.preventDefault();
    const reasons={statement:'New statement. No prior lookup.',selected:'Only the requested excerpts went to the provider.',
      missing:'No eligible prior tag. No excerpts sent.',conflict:'Competing statements. Both withheld.'};
    right.replaceChildren(el('div','right-label','TURN '+(index+1)+'  /  '+(live?'API':'LOCAL RUN 1')),
      el('h2','',labels[index]),el('p','sub',reasons[b.reason]||b.reason));
    const table=el('table','');
    for(const items of [
      ['Measure','Normal','Shared'],['Checks',a.checks,b.checks],['Read · ms',ms(a.readNs),ms(b.readNs)],
      ['Provider · ms',ms(a.providerNs),ms(b.providerNs)],['Capture · ms',ms(a.captureNs),ms(b.captureNs)],
      ['Total · ms',ms(a.totalNs),ms(b.totalNs)]
    ]) {
      const tr=el('tr','');
      for(const item of items) tr.append(el('td','',item));
      table.append(tr);
    }
    right.append(table,el('div','right-label','PRIOR RECORDS  /  CUT '+b.cut));
    const groups=new Map();
    for(const q of b.quotes) {
      if(!groups.has(q.source)){
        const card=el('div','record-card');
        card.append(button('Turn '+q.turn+' · '+q.grade+' · quoted',()=>go(q.turn-1),'link'));
        groups.set(q.source,card);
        right.append(card);
      }
      groups.get(q.source).append(el('div','quote',q.text));
    }
    if(!groups.size) right.append(el('div','small','No prior excerpts'));
    const ids=el('details','');
    ids.append(el('summary','','Record identifiers'));
    for(const [name,id] of [...Array.from(groups.keys(),id=>['Prior',id]),['Prompt',b.ids.prompt],['Reply',b.ids.reply]])
      ids.append(el('div','rc-id',name+'  '+id));
    right.append(ids,el('p','sub','Same ordered context in both readers. The shared check expires before the provider call.'),
      el('p','sub',live?'Network time varies. One run cannot establish an API speedup.':'Each provider reply is scripted. Timings include capture and exclude screen rendering.'));
  }
  window.addEventListener('keydown',e=>{
    if(e.key==='ArrowRight') go(index+1);
    if(e.key==='ArrowLeft') go(index-1);
  });
  go(index);
})();
