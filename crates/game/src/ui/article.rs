//! บทความจากเว็บท่องเอกภพ พร้อมระดับความเชื่อมั่นและแหล่งอ้างอิง

use super::state;
use leptos::prelude::*;
use te_content::{Block, Rich, Span, Topic, library};
use tg_sim::places::{source_of, unlocks};

#[component]
fn Text(rich: Rich, topic: &'static Topic) -> impl IntoView {
    let s = state();
    rich.into_iter()
        .map(|x| match x {
            Span::Text(t) => t.into_any(),
            Span::Bold(t) => view! { <strong>{t}</strong> }.into_any(),
            Span::Link { slug, text } => {
                view! { <button type="button" class="link" on:click=move |_| s.read(&slug)>{text}</button> }.into_any()
            }
            Span::Cite(i) => topic
                .sources
                .get(i)
                .and_then(|k| library().source(k))
                .map(|s| {
                    view! {
                        <a class="cite" href=s.url.as_str() target="_blank" rel="noopener" title=format!("{} ({})", s.title, s.by)>
                            {i + 1}
                        </a>
                    }
                })
                .into_any(),
        })
        .collect_view()
}

fn host(url: &str) -> &str {
    url.trim_start_matches("https://").split('/').next().unwrap_or(url).trim_start_matches("www.")
}

#[component]
pub fn Article(topic: &'static Topic) -> impl IntoView {
    let s = state();
    let lib = library();
    let text = move |r: &Rich| view! { <Text rich=r.clone() topic=topic /> };
    let place = source_of(&topic.slug);
    view! {
        <article class="text" style=format!("--accent:{}", topic.accent)>
            <h1>{topic.th.as_str()}</h1>
            <p class="en" lang="en">{topic.en.as_str()}</p>
            <p class="lead">{text(&topic.lead)}</p>
            {place.map(|p| view! {
                <p class="from">
                    <button type="button" class="link" on:click=move |_| s.go(p.slug)>{format!("ไปที่ {}", super::title_of(p))}</button>
                </p>
            })}
            {place.map(|p| {
                let known = s.progress.with(|x| x.topics());
                let near: Vec<_> = unlocks(p).filter(|x| *x != topic.slug && known.contains(x)).filter_map(|x| lib.topic(x)).collect();
                (!near.is_empty()).then(|| view! {
                    <div class="kin">
                        <span>"ได้จากที่เดียวกัน"</span>
                        {near.into_iter().map(|t| view! { <button type="button" class="link" on:click=move |_| s.read(&t.slug)>{t.th.as_str()}</button> }).collect_view()}
                    </div>
                })
            })}
            {(!topic.facts.is_empty()).then(|| view! {
                <dl class="facts">
                    {topic.facts.iter().map(|f| view! { <div><dt>{f.label.as_str()}</dt><dd>{text(&f.value)}</dd></div> }).collect_view()}
                </dl>
            })}
            {topic
                .sections
                .iter()
                .map(|x| {
                    view! {
                        <section>
                            <h2>{x.title.as_str()}</h2>
                            <p class=format!("level {}", x.level.class())>{x.level.label()}</p>
                            {x
                                .blocks
                                .iter()
                                .map(|b| match b {
                                    Block::Para(r) => view! { <p>{text(r)}</p> }.into_any(),
                                    Block::List(items) => {
                                        view! { <ul>{items.iter().map(|r| view! { <li>{text(r)}</li> }).collect_view()}</ul> }.into_any()
                                    }
                                    Block::Equation { formula, note } => {
                                        view! {
                                            <figure class="eq">
                                                <div class="formula" tabindex="0">{formula.as_str()}</div>
                                                <figcaption>{text(note)}</figcaption>
                                            </figure>
                                        }
                                            .into_any()
                                    }
                                })
                                .collect_view()}
                        </section>
                    }
                })
                .collect_view()}
            <h2 class="small">"แหล่งอ้างอิง"</h2>
            <ol class="refs">
                {topic
                    .sources
                    .iter()
                    .filter_map(|k| lib.source(k))
                    .map(|s| {
                        view! {
                            <li>
                                <a href=s.url.as_str() target="_blank" rel="noopener">{s.title.as_str()}</a>
                                <small>{s.by.as_str()} " · " {host(&s.url)}</small>
                            </li>
                        }
                    })
                    .collect_view()}
            </ol>
            {place.filter(|p| !p.note.is_empty()).map(|p| view! { <p class="note">"ภาพในเกม: "{p.note}</p> })}
        </article>
    }
}
