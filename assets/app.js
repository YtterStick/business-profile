(function () {
  var THEME_KEY = 'studio-theme';
  var root = document.documentElement;
  var themeBtn = document.querySelector('[data-theme-toggle]');
  var themeLabel = document.querySelector('[data-theme-label]');

  function syncThemeUI() {
    var current = root.getAttribute('data-theme') === 'dark' ? 'dark' : 'light';
    if (themeLabel) {
      themeLabel.textContent = current === 'dark' ? 'Light' : 'Dark';
    }
    if (themeBtn) {
      themeBtn.setAttribute(
        'aria-label',
        current === 'dark' ? 'Switch to light theme' : 'Switch to dark theme'
      );
    }
    var metaTheme = document.querySelector('meta[name="theme-color"]');
    if (metaTheme) {
      metaTheme.setAttribute('content', current === 'dark' ? '#060D1A' : '#0B1B34');
    }
  }

  syncThemeUI();

  if (themeBtn) {
    themeBtn.addEventListener('click', function () {
      var next = root.getAttribute('data-theme') === 'dark' ? 'light' : 'dark';
      root.setAttribute('data-theme', next);
      try {
        localStorage.setItem(THEME_KEY, next);
      } catch (err) {
        /* ignore storage restrictions */
      }
      syncThemeUI();
    });
  }

  // Accessible tab switcher for product architecture previews
  var groups = document.querySelectorAll('[data-tab-group]');
  groups.forEach(function (group) {
    var tabs = Array.prototype.slice.call(group.querySelectorAll('[role="tab"]'));
    var panels = Array.prototype.slice.call(group.querySelectorAll('[role="tabpanel"]'));

    function activateTab(tab, moveFocus) {
      var targetId = tab.getAttribute('data-tab-target');
      tabs.forEach(function (t) {
        var isActive = t === tab;
        t.classList.toggle('is-active', isActive);
        t.setAttribute('aria-selected', isActive ? 'true' : 'false');
        t.setAttribute('tabindex', isActive ? '0' : '-1');
      });
      panels.forEach(function (p) {
        if (p.id === targetId) {
          p.removeAttribute('hidden');
          p.classList.remove('is-animating');
          void p.offsetWidth;
          p.classList.add('is-animating');
        } else {
          p.setAttribute('hidden', '');
          p.classList.remove('is-animating');
        }
      });
      if (moveFocus) {
        tab.focus();
      }
    }

    tabs.forEach(function (tab, index) {
      tab.setAttribute('tabindex', index === 0 ? '0' : '-1');
      tab.addEventListener('click', function () {
        activateTab(tab, false);
      });
      tab.addEventListener('keydown', function (event) {
        var nextIndex = null;
        if (event.key === 'ArrowRight') {
          nextIndex = (index + 1) % tabs.length;
        } else if (event.key === 'ArrowLeft') {
          nextIndex = (index - 1 + tabs.length) % tabs.length;
        } else if (event.key === 'Home') {
          nextIndex = 0;
        } else if (event.key === 'End') {
          nextIndex = tabs.length - 1;
        }
        if (nextIndex !== null) {
          event.preventDefault();
          activateTab(tabs[nextIndex], true);
        }
      });
    });
  });

  // Mobile navigation toggle
  var navToggle = document.querySelector('[data-nav-toggle]');
  var nav = document.getElementById('primary-nav');
  if (navToggle && nav) {
    navToggle.addEventListener('click', function () {
      var isOpen = nav.classList.toggle('is-open');
      navToggle.setAttribute('aria-expanded', isOpen ? 'true' : 'false');
    });

    nav.querySelectorAll('a').forEach(function (link) {
      link.addEventListener('click', function () {
        nav.classList.remove('is-open');
        navToggle.setAttribute('aria-expanded', 'false');
      });
    });
  }

  // Subtle executive scroll-reveal animation (honors reduced motion)
  var revealEls = Array.prototype.slice.call(document.querySelectorAll('[data-reveal]'));
  var reduceMotion = window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches;

  function revealNow(el) {
    el.classList.add('is-revealed');
  }

  if (revealEls.length > 0) {
    revealEls.forEach(function (el) {
      var delay = el.getAttribute('data-reveal-delay');
      if (delay) {
        el.style.setProperty('--reveal-delay', delay + 'ms');
      }
    });

    if (reduceMotion || !('IntersectionObserver' in window)) {
      revealEls.forEach(revealNow);
    } else {
      var io = new IntersectionObserver(
        function (entries) {
          entries.forEach(function (entry) {
            if (entry.isIntersecting) {
              revealNow(entry.target);
              io.unobserve(entry.target);
            }
          });
        },
        {
          threshold: 0.06,
          rootMargin: '0px 0px -24px 0px',
        }
      );

      var vh = window.innerHeight || document.documentElement.clientHeight;
      revealEls.forEach(function (el) {
        var rect = el.getBoundingClientRect();
        if (rect.top < vh * 0.96) {
          revealNow(el);
        } else {
          io.observe(el);
        }
      });
    }
  }

  // Scroll reading progress hairline, header shadow, parallax depth, and safety reveal sweep
  var header = document.querySelector('.site-header');
  var progressBar = document.querySelector('[data-scroll-progress]');
  var parallaxEls = Array.prototype.slice.call(
    document.querySelectorAll('[data-parallax="stage"]')
  );
  var isHome = window.location.pathname === '/' || window.location.pathname === '/index.html';
  var sectionIds = ['products', 'capabilities', 'engagement'];
  var sectionEls = isHome
    ? sectionIds
        .map(function (id) {
          return document.getElementById(id);
        })
        .filter(Boolean)
    : [];
  var sectionLinks = isHome
    ? sectionIds.map(function (id) {
        return document.querySelector('.site-nav a[href="/#' + id + '"]');
      })
    : [];

  var rafPending = false;
  function updateOnScroll() {
    rafPending = false;
    var scrollY = window.scrollY || window.pageYOffset || 0;
    var winH = window.innerHeight || document.documentElement.clientHeight || 0;
    var docHeight = Math.max(
      document.documentElement.scrollHeight - winH,
      0
    );
    var progress = docHeight > 0 ? Math.min(Math.max(scrollY / docHeight, 0), 1) : 0;

    if (header) {
      header.classList.toggle('is-scrolled', scrollY > 8);
    }
    if (progressBar) {
      progressBar.style.transform = 'scaleX(' + progress.toFixed(4) + ')';
    }

    // Safety sweep: guarantee no card stays hidden on rapid scrolls
    if (revealEls.length > 0 && winH > 0) {
      revealEls.forEach(function (el) {
        if (!el.classList.contains('is-revealed')) {
          var rect = el.getBoundingClientRect();
          if (rect.top < winH * 0.96) {
            revealNow(el);
          }
        }
      });
    }

    // Subtle desktop scroll-linked parallax on portfolio showcase frames
    if (!reduceMotion && parallaxEls.length > 0) {
      var allowParallax = window.innerWidth >= 1081;
      parallaxEls.forEach(function (el) {
        if (!allowParallax) {
          el.style.removeProperty('--parallax-y');
          return;
        }
        var rect = el.getBoundingClientRect();
        var centerOffset = (rect.top + rect.height / 2 - winH / 2) / Math.max(winH, 1);
        var clamped = Math.max(-1, Math.min(1, centerOffset));
        var shift = (clamped * 12).toFixed(2);
        el.style.setProperty('--parallax-y', shift + 'px');
      });
    }

    if (sectionEls.length > 0) {
      var activeIdx = -1;
      var marker = scrollY + 180;
      sectionEls.forEach(function (sec, idx) {
        if (sec.offsetTop <= marker) {
          activeIdx = idx;
        }
      });
      sectionLinks.forEach(function (lnk, idx) {
        if (lnk) {
          lnk.classList.toggle('is-active', idx === activeIdx);
        }
      });
    }
  }

  function scheduleScrollUpdate() {
    if (!rafPending) {
      rafPending = true;
      window.requestAnimationFrame(updateOnScroll);
    }
  }

  window.addEventListener('scroll', scheduleScrollUpdate, { passive: true });
  window.addEventListener('resize', scheduleScrollUpdate, { passive: true });
  updateOnScroll();

  // Accessible Contact Modal Drawer + Copy Email + Project Brief Submission
  var drawer = document.getElementById('contact-drawer');
  var inquiryForm = document.getElementById('inquiry-form');
  var confirmPanel = document.getElementById('inquiry-confirmation');
  var confirmEmail = document.querySelector('[data-confirm-email]');
  var confirmTrack = document.querySelector('[data-confirm-track]');
  var resetInquiryBtn = document.querySelector('[data-reset-inquiry]');
  var statusBox = document.querySelector('[data-form-status]');
  var submitBtn = document.querySelector('[data-submit-btn]');
  var openButtons = Array.prototype.slice.call(document.querySelectorAll('[data-open-drawer]'));
  var closeButtons = Array.prototype.slice.call(document.querySelectorAll('[data-close-drawer]'));
  var lastFocused = null;

  function showFormView() {
    if (confirmPanel) confirmPanel.setAttribute('hidden', '');
    if (inquiryForm) inquiryForm.removeAttribute('hidden');
    if (statusBox) {
      statusBox.setAttribute('hidden', '');
      statusBox.textContent = '';
    }
  }

  function showConfirmationView(email, track) {
    if (inquiryForm) inquiryForm.setAttribute('hidden', '');
    if (statusBox) {
      statusBox.setAttribute('hidden', '');
      statusBox.textContent = '';
    }
    if (confirmEmail) confirmEmail.textContent = email;
    if (confirmTrack) confirmTrack.textContent = track;
    if (confirmPanel) {
      confirmPanel.removeAttribute('hidden');
      confirmPanel.focus();
    }
  }

  function openDrawer(trigger) {
    if (!drawer) return;
    lastFocused = trigger || document.activeElement;
    if (confirmPanel && !confirmPanel.hasAttribute('hidden') && inquiryForm) {
      inquiryForm.reset();
    }
    showFormView();
    if (trigger && trigger.getAttribute('data-track')) {
      var targetRadio = drawer.querySelector(
        'input[name="track"][value="' + trigger.getAttribute('data-track') + '"]'
      );
      if (targetRadio) targetRadio.checked = true;
    }
    drawer.removeAttribute('hidden');
    drawer.setAttribute('aria-hidden', 'false');
    document.body.classList.add('drawer-open');
    window.requestAnimationFrame(function () {
      drawer.classList.add('is-open');
      var nameInput = drawer.querySelector('#inquiry-name');
      if (nameInput) nameInput.focus();
    });
  }

  function closeDrawer() {
    if (!drawer || drawer.hasAttribute('hidden')) return;
    if (lastFocused && typeof lastFocused.focus === 'function') {
      lastFocused.focus();
    } else if (document.activeElement && drawer.contains(document.activeElement)) {
      document.activeElement.blur();
    }
    drawer.classList.remove('is-open');
    drawer.setAttribute('aria-hidden', 'true');
    document.body.classList.remove('drawer-open');
    window.setTimeout(function () {
      if (!drawer.classList.contains('is-open')) {
        drawer.setAttribute('hidden', '');
      }
    }, 220);
  }

  openButtons.forEach(function (btn) {
    btn.addEventListener('click', function () {
      openDrawer(btn);
    });
  });

  closeButtons.forEach(function (btn) {
    btn.addEventListener('click', closeDrawer);
  });

  if (resetInquiryBtn) {
    resetInquiryBtn.addEventListener('click', function () {
      showFormView();
      var nameInput = drawer ? drawer.querySelector('#inquiry-name') : null;
      if (nameInput) nameInput.focus();
    });
  }

  document.addEventListener('keydown', function (event) {
    if (event.key === 'Escape' && drawer && !drawer.hasAttribute('hidden')) {
      closeDrawer();
    }
  });

  // Direct email copy-to-clipboard
  var copyBtn = document.querySelector('[data-copy-email]');
  if (copyBtn) {
    copyBtn.addEventListener('click', function () {
      var email = copyBtn.getAttribute('data-copy-email') || '';
      var origLabel = 'Copy Email';

      function markCopied() {
        copyBtn.textContent = 'Copied';
        copyBtn.classList.add('is-copied');
        window.setTimeout(function () {
          copyBtn.textContent = origLabel;
          copyBtn.classList.remove('is-copied');
        }, 1800);
      }

      if (navigator.clipboard && navigator.clipboard.writeText) {
        navigator.clipboard.writeText(email).then(markCopied).catch(function () {
          fallbackCopy(email, markCopied);
        });
      } else {
        fallbackCopy(email, markCopied);
      }
    });
  }

  function fallbackCopy(text, onDone) {
    var temp = document.createElement('textarea');
    temp.value = text;
    temp.setAttribute('readonly', '');
    temp.style.position = 'fixed';
    temp.style.left = '-9999px';
    document.body.appendChild(temp);
    temp.select();
    try {
      document.execCommand('copy');
      onDone();
    } catch (err) {
      /* ignore copy failure */
    }
    document.body.removeChild(temp);
  }

  // Project brief submission handler
  function showFormStatus(kind, message) {
    if (!statusBox) return;
    statusBox.textContent = message;
    statusBox.className = 'drawer-status ' + (kind === 'error' ? 'is-error' : 'is-success');
    statusBox.removeAttribute('hidden');
  }

  if (inquiryForm) {
    inquiryForm.addEventListener('submit', function (event) {
      event.preventDefault();
      var nameVal = (inquiryForm.name.value || '').trim();
      var emailVal = (inquiryForm.email.value || '').trim();
      var messageVal = (inquiryForm.message.value || '').trim();
      var checkedTrack = inquiryForm.querySelector('input[name="track"]:checked');
      var trackVal = checkedTrack ? checkedTrack.value : 'Custom Multi-Tenant SaaS';

      if (!nameVal || !emailVal || !messageVal) {
        showFormStatus('error', 'Please complete your name, work email, and project brief.');
        return;
      }

      if (emailVal.indexOf('@') === -1 || emailVal.indexOf('.') === -1) {
        showFormStatus('error', 'Please enter a valid work email address.');
        return;
      }

      if (submitBtn) {
        submitBtn.disabled = true;
        submitBtn.textContent = 'Sending...';
      }

      var apiMeta = document.querySelector('meta[name="api-base"]');
      var apiBase = apiMeta ? (apiMeta.getAttribute('content') || '').trim().replace(/\/+$/, '') : '';
      var inquiryUrl = (apiBase ? apiBase : '') + '/api/inquiries';

      fetch(inquiryUrl, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          name: nameVal,
          email: emailVal,
          track: trackVal,
          message: messageVal,
        }),
      })
        .then(function (resp) {
          return resp.json().then(function (data) {
            return { ok: resp.ok, data: data };
          });
        })
        .then(function (res) {
          if (res.ok) {
            inquiryForm.reset();
            showConfirmationView(emailVal, trackVal);
          } else {
            showFormStatus(
              'error',
              (res.data && res.data.error) || 'Could not submit inquiry. Please use direct email.'
            );
          }
        })
        .catch(function () {
          showFormStatus(
            'error',
            'Could not reach the server right now. Please try again or copy the direct email above.'
          );
        })
        .finally(function () {
          if (submitBtn) {
            submitBtn.disabled = false;
            submitBtn.textContent = 'Send Project Brief';
          }
        });
    });
  }
})();
