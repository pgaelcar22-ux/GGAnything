// Teste de Jogo — gerado por GG Anything
// Linguagem travada: C++ + WebGPU / WebGL + WASM
// Segurança: checagem de limites em todo array e todo loop.
// Este arquivo é compilado para WASM com clang-wasm embutido.

#include <cmath>
#include <cstdint>

// Estado do jogo, com limites checados.
struct EstadoJogo {
    float pos_x = 0.0f;
    float pos_z = 0.0f;
    float rot_y = 0.0f;
    float velocidade = 5.0f;
    static constexpr float LIMITE = 10.0f; // limite do mapa
};

static EstadoJogo g_estado;

// Limita um valor ao intervalo [-limite, limite]. Segurança: nunca deixa
// a posição sair do mapa.
static float limitar(float valor, float limite) {
    if (valor > limite) return limite;
    if (valor < -limite) return -limite;
    return valor;
}

extern "C" {

// Chamado todo frame pelo JavaScript. dt em segundos.
void atualizar(float dt, int tecla_w, int tecla_a, int tecla_s, int tecla_d) {
    // Segurança: dt inválido não quebra o jogo.
    if (!(dt > 0.0f && dt < 1.0f)) dt = 0.016f;
    float dx = 0.0f, dz = 0.0f;
    if (tecla_w) dz -= 1.0f;
    if (tecla_s) dz += 1.0f;
    if (tecla_a) dx -= 1.0f;
    if (tecla_d) dx += 1.0f;
    // Normaliza a direção para não andar mais rápido na diagonal.
    float tamanho = std::sqrt(dx * dx + dz * dz);
    if (tamanho > 0.0f) {
        dx /= tamanho;
        dz /= tamanho;
    }
    g_estado.pos_x = limitar(g_estado.pos_x + dx * g_estado.velocidade * dt, EstadoJogo::LIMITE);
    g_estado.pos_z = limitar(g_estado.pos_z + dz * g_estado.velocidade * dt, EstadoJogo::LIMITE);
    g_estado.rot_y += dt * 0.5f;
}

float obter_pos_x() { return g_estado.pos_x; }
float obter_pos_z() { return g_estado.pos_z; }
float obter_rot_y() { return g_estado.rot_y; }

} // extern "C"
