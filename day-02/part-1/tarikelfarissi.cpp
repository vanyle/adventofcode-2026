#pragma GCC target("avx2,bmi,bmi2,popcnt,lzcnt")

#include <chrono>
#include <iostream>
#include <span>
#include <sstream>
#include <string>
#include <array>

std::string Run(const std::string& input) {
  std::array<int, 24> orderSteps {};
  orderSteps[16] = 0;// red (r)
  orderSteps[13] = 1;// orange (o)
  orderSteps[23] = 2;// yellow (y)
  orderSteps[5]  = 3;// green (g)
  orderSteps[0]  = 4;// blue (b)
  orderSteps[20] = 5;// violet (v)
  int nbJumps = 0;
  int previousVal = 0;
  for (const char& currentChar : input) {
    int currentVal = orderSteps[currentChar - 'b'];
    nbJumps += ((currentVal - previousVal + 5) % 6) + 1;
    previousVal = currentVal;
  }
  return std::to_string(nbJumps);
}

int main(int argc, char* argv[]) {
  if (argc < 2) {
    std::cout << "Missing one argument" << std::endl;
    exit(1);
  }
  auto args = std::span(argv, static_cast<size_t>(argc));

  auto start = std::chrono::high_resolution_clock::now();
  auto answer = Run(args[1]);
  auto end = std::chrono::high_resolution_clock::now();

  std::cout << "_duration:"
            << std::chrono::duration<float, std::milli>(end - start).count()
            << "\n";

  std::cout << answer << "\n";
  return 0;
}
