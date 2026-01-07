// ===== Particle System =====
class ParticleSystem {
    constructor() {
        this.canvas = document.getElementById('particles');
        this.ctx = this.canvas.getContext('2d');
        this.particles = [];
        this.particleCount = 100;
        this.connectionDistance = 150;
        this.mouseDistance = 200;
        this.mouse = { x: null, y: null };

        this.init();
    }

    init() {
        this.resize();
        this.createParticles();
        this.addEventListeners();
        this.animate();
    }

    resize() {
        this.canvas.width = window.innerWidth;
        this.canvas.height = window.innerHeight;
    }

    createParticles() {
        this.particles = [];
        for (let i = 0; i < this.particleCount; i++) {
            this.particles.push({
                x: Math.random() * this.canvas.width,
                y: Math.random() * this.canvas.height,
                vx: (Math.random() - 0.5) * 0.5,
                vy: (Math.random() - 0.5) * 0.5,
                radius: Math.random() * 2 + 1,
                opacity: Math.random() * 0.5 + 0.2
            });
        }
    }

    addEventListeners() {
        window.addEventListener('resize', () => {
            this.resize();
            this.createParticles();
        });

        window.addEventListener('mousemove', (e) => {
            this.mouse.x = e.clientX;
            this.mouse.y = e.clientY;
        });

        window.addEventListener('mouseout', () => {
            this.mouse.x = null;
            this.mouse.y = null;
        });
    }

    animate() {
        this.ctx.clearRect(0, 0, this.canvas.width, this.canvas.height);

        // Update and draw particles
        this.particles.forEach((particle, i) => {
            // Update position
            particle.x += particle.vx;
            particle.y += particle.vy;

            // Bounce off edges
            if (particle.x < 0 || particle.x > this.canvas.width) particle.vx *= -1;
            if (particle.y < 0 || particle.y > this.canvas.height) particle.vy *= -1;

            // Mouse interaction
            if (this.mouse.x !== null) {
                const dx = this.mouse.x - particle.x;
                const dy = this.mouse.y - particle.y;
                const dist = Math.sqrt(dx * dx + dy * dy);

                if (dist < this.mouseDistance) {
                    const force = (this.mouseDistance - dist) / this.mouseDistance;
                    particle.x -= dx * force * 0.03;
                    particle.y -= dy * force * 0.03;
                }
            }

            // Draw particle
            this.ctx.beginPath();
            this.ctx.arc(particle.x, particle.y, particle.radius, 0, Math.PI * 2);
            this.ctx.fillStyle = `rgba(249, 115, 22, ${particle.opacity})`;
            this.ctx.fill();

            // Draw connections
            for (let j = i + 1; j < this.particles.length; j++) {
                const p2 = this.particles[j];
                const dx = p2.x - particle.x;
                const dy = p2.y - particle.y;
                const dist = Math.sqrt(dx * dx + dy * dy);

                if (dist < this.connectionDistance) {
                    const opacity = (1 - dist / this.connectionDistance) * 0.2;
                    this.ctx.beginPath();
                    this.ctx.moveTo(particle.x, particle.y);
                    this.ctx.lineTo(p2.x, p2.y);
                    this.ctx.strokeStyle = `rgba(249, 115, 22, ${opacity})`;
                    this.ctx.stroke();
                }
            }
        });

        requestAnimationFrame(() => this.animate());
    }
}

// ===== Typewriter Effect =====
class Typewriter {
    constructor(elementId, commands, outputElementId) {
        this.element = document.getElementById(elementId);
        this.outputElement = document.getElementById(outputElementId);
        this.commands = commands;
        this.currentCommand = 0;
        this.currentChar = 0;
        this.isTyping = true;
        this.typingSpeed = 100;

        this.start();
    }

    async start() {
        while (true) {
            await this.typeCommand();
            await this.showOutput();
            await this.wait(2000);
            this.clear();
            await this.wait(500);
            this.currentCommand = (this.currentCommand + 1) % this.commands.length;
        }
    }

    async typeCommand() {
        const command = this.commands[this.currentCommand];
        this.element.textContent = '';

        for (let i = 0; i <= command.length; i++) {
            this.element.textContent = command.substring(0, i);
            await this.wait(this.typingSpeed + (Math.random() - 0.5) * 50);
        }
    }

    async showOutput() {
        const command = this.commands[this.currentCommand];
        const output = this.getOutputForCommand(command);

        if (this.outputElement) {
            this.outputElement.innerHTML = '';

            for (const line of output) {
                const lineEl = document.createElement('div');
                lineEl.className = 'line';
                lineEl.innerHTML = `
                    <span class="icon">${line.icon}</span>
                    <span class="perms">${line.perms}</span>
                    <span class="size">${line.size}</span>
                    <span class="name">${line.name}</span>
                `;
                this.outputElement.appendChild(lineEl);
                await this.wait(100);
            }
        }
    }

    getOutputForCommand(command) {
        const files = [
            { name: 'src', icon: '📁', perms: 'drwxr-xr-x', size: '' },
            { name: 'Cargo.toml', icon: '📄', perms: '-rw-r--r--', size: '1.2 KiB' },
            { name: 'README.md', icon: '📄', perms: '-rw-r--r--', size: '3.8 KiB' },
            { name: 'LICENSE', icon: '📄', perms: '-rw-r--r--', size: '1.1 KiB' },
            { name: 'target', icon: '📁', perms: 'drwxr-xr-x', size: '' },
        ];

        if (command.includes('--no-color')) {
            return files.map(f => ({ ...f, icon: '📁'[f.name.includes('.') ? 1 : 0] }));
        }

        return files;
    }

    clear() {
        if (this.outputElement) {
            this.outputElement.innerHTML = '';
        }
    }

    wait(ms) {
        return new Promise(resolve => setTimeout(resolve, ms));
    }
}

// ===== Demo Terminal =====
class DemoTerminal {
    constructor() {
        this.output = document.getElementById('demo-output');
        this.commandButtons = document.querySelectorAll('.cmd-btn');

        this.fileSystem = {
            'src': { type: 'dir', children: ['main.rs', 'args.rs', 'color.rs'] },
            'Cargo.toml': { type: 'file', size: '1.2 KiB', perms: '-rw-r--r--' },
            'README.md': { type: 'file', size: '3.8 KiB', perms: '-rw-r--r--' },
            'LICENSE': { type: 'file', size: '1.1 KiB', perms: '-rw-r--r--' },
            'target': { type: 'dir', children: ['debug', 'release'] },
            'examples': { type: 'dir', children: ['basic.rs', 'advanced.rs'] },
        };

        this.init();
    }

    init() {
        this.commandButtons.forEach(btn => {
            btn.addEventListener('click', () => {
                const cmd = btn.dataset.cmd;
                this.runCommand(cmd);
            });
        });

        // Show initial output
        this.runCommand('exa-lite');
    }

    runCommand(cmd) {
        this.output.innerHTML = '';

        let items = [];

        if (cmd.includes('--filter dir')) {
            items = Object.entries(this.fileSystem).filter(([_, v]) => v.type === 'dir');
        } else {
            items = Object.entries(this.fileSystem);
        }

        const noColor = cmd.includes('--no-color');

        items.forEach(([name, data], index) => {
            setTimeout(() => {
                const line = document.createElement('div');
                line.className = 'line';

                const icon = data.type === 'dir' ? '📁' : '📄';
                const perms = data.perms || (data.type === 'dir' ? 'drwxr-xr-x' : '-rw-r--r--');
                const size = data.size || '';
                const colorStyle = noColor ? '' : `style="color: ${this.getColor(name)}"`;

                line.innerHTML = `
                    <span class="icon">${icon}</span>
                    <span class="perms">${perms}</span>
                    ${size ? `<span class="size">${size}</span>` : '<span class="size"></span>'}
                    <span class="name" ${colorStyle}>${name}</span>
                `;

                this.output.appendChild(line);
            }, index * 100);
        });
    }

    getColor(name) {
        if (name.endsWith('.rs')) return '#f39c12';
        if (name.endsWith('.md')) return '#3498db';
        if (name.endsWith('.toml')) return '#e74c3c';
        return '#00d9ff';
    }
}

// ===== Copy to Clipboard =====
class CopyButton {
    constructor() {
        this.buttons = document.querySelectorAll('.copy-btn');
        this.init();
    }

    init() {
        this.buttons.forEach(btn => {
            btn.addEventListener('click', async () => {
                const text = btn.dataset.copy;
                try {
                    await navigator.clipboard.writeText(text);
                    this.showCopied(btn);
                } catch (err) {
                    // Fallback for older browsers
                    this.fallbackCopy(text);
                    this.showCopied(btn);
                }
            });
        });
    }

    fallbackCopy(text) {
        const textArea = document.createElement('textarea');
        textArea.value = text;
        textArea.style.position = 'fixed';
        textArea.style.left = '-999999px';
        document.body.appendChild(textArea);
        textArea.select();
        document.execCommand('copy');
        document.body.removeChild(textArea);
    }

    showCopied(btn) {
        btn.classList.add('copied');
        const originalHTML = btn.innerHTML;
        btn.innerHTML = '<svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M20 6L9 17l-5-5"/></svg>';

        setTimeout(() => {
            btn.classList.remove('copied');
            btn.innerHTML = originalHTML;
        }, 2000);
    }
}

// ===== Smooth Scroll =====
document.querySelectorAll('a[href^="#"]').forEach(anchor => {
    anchor.addEventListener('click', function (e) {
        e.preventDefault();
        const target = document.querySelector(this.getAttribute('href'));
        if (target) {
            target.scrollIntoView({
                behavior: 'smooth',
                block: 'start'
            });
        }
    });
});

// ===== Intersection Observer for Animations =====
const observerOptions = {
    threshold: 0.1,
    rootMargin: '0px 0px -50px 0px'
};

const observer = new IntersectionObserver((entries) => {
    entries.forEach(entry => {
        if (entry.isIntersecting) {
            entry.target.style.opacity = '1';
            entry.target.style.transform = 'translateY(0)';
        }
    });
}, observerOptions);

// Observe feature cards
document.querySelectorAll('.feature-card').forEach((card, index) => {
    card.style.opacity = '0';
    card.style.transform = 'translateY(30px)';
    card.style.transition = `all 0.6s ease ${index * 0.1}s`;
    observer.observe(card);
});

// Observe install cards
document.querySelectorAll('.install-card').forEach((card, index) => {
    card.style.opacity = '0';
    card.style.transform = 'translateY(30px)';
    card.style.transition = `all 0.6s ease ${index * 0.1}s`;
    observer.observe(card);
});

// ===== Initialize Everything =====
document.addEventListener('DOMContentLoaded', () => {
    // Initialize particle system
    new ParticleSystem();

    // Initialize typewriter effect
    const commands = ['exa-lite', 'exa-lite -r', 'exa-lite --filter dir'];
    new Typewriter('typewriter', commands, 'terminal-output');

    // Initialize demo terminal
    new DemoTerminal();

    // Initialize copy buttons
    new CopyButton();
});

// ===== Parallax Effect on Hero =====
window.addEventListener('scroll', () => {
    const hero = document.querySelector('.hero-content');
    const scrolled = window.pageYOffset;

    if (hero && scrolled < window.innerHeight) {
        hero.style.transform = `translateY(${scrolled * 0.3}px)`;
        hero.style.opacity = 1 - (scrolled / window.innerHeight) * 0.5;
    }
});

// ===== Install Card Selection =====
document.querySelectorAll('.install-card').forEach(card => {
    card.addEventListener('click', () => {
        document.querySelectorAll('.install-card').forEach(c => {
            c.classList.remove('install-active');
        });
        card.classList.add('install-active');
    });
});
